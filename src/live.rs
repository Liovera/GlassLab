//! What's behind the window, from the GPU, as Windows 7's DWM did it: every window's own picture is already there
//! (Windows.Graphics.Capture hands it over as it changes, without copying), a shader puts them on each other and two
//! more frost them; only the frosted picture, a quarter of the pixels, comes back for frosted::pane.
//! Needs Windows 11: before it, Windows draws a yellow border around a captured window. behind.rs does without this then.
use crate::{behind::printed_window, frosted::{frost_kernel, Frosted, BEST}};
use std::{sync::mpsc::{sync_channel, Receiver}, time::{Duration, Instant}};
use windows::{core::{factory, s, Interface, Result, HSTRING, PCSTR},
    Foundation::Metadata::ApiInformation,
    Graphics::{Capture::*, DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat}, SizeInt32},
    Win32::{Foundation::{E_FAIL, HMODULE, HWND},
        Graphics::{Direct3D::{Fxc::D3DCompile, *}, Direct3D11::*, Dxgi::{Common::*, IDXGIDevice}},
        System::WinRT::{Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess}, Graphics::Capture::IGraphicsCaptureItemInterop}}};

/// `corner`: one triangle over the whole viewport. `put`: a window as it is. `across`: halves the size (a linear
/// look-up between four pixels is their average) and blurs along x; `down` blurs along y. K: the blur's weights.
const HLSL: &str = "
Texture2D t : register(t0); SamplerState s : register(s0);
struct V { float4 p : SV_Position; float2 uv : TEXCOORD; };
V corner(uint i : SV_VertexID) { V v; v.uv = float2((i << 1) & 2, i & 2); v.p = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1); return v; }
float4 put(V v) : SV_Target { return t.Load(int3(v.uv * size(t), 0)); }
float4 across(V v) : SV_Target { float2 d = size(t); float4 c = 0;
  [unroll] for (int i = -R; i <= R; i++) c += K[i + R] * t.SampleLevel(s, ((floor(v.p.xy) + float2(i, 0)) * 2 + 1) / d, 0); return c; }
float4 down(V v) : SV_Target { int h = size(t).y; float4 c = 0;
  [unroll] for (int i = -R; i <= R; i++) c += K[i + R] * t.Load(int3(v.p.x, clamp((int)v.p.y + i, 0, h - 1), 0)); return float4(c.rgb, 1); }
";

/// A window under ours and its bounds on screen
pub type Under = (usize, [i32; 4]);

/// A window's pictures as they come: `now` is the newest, valid while its frame is held
struct Shot { win: usize, from: Source, size: SizeInt32, now: Option<(Option<Direct3D11CaptureFrame>, ID3D11ShaderResourceView)> }

enum Source {
    Capture(Direct3D11CaptureFramePool, GraphicsCaptureSession),
    /// Windows doesn't let the desktop and the taskbar be captured: a thread draws them with PrintWindow, twice a
    /// second, and sends what changed; it ends with this
    Printed(Receiver<(Vec<u8>, [i32; 4])>),
}

impl Drop for Source {
    fn drop(&mut self) { if let Source::Capture(pool, session) = self { let _ = session.Close(); let _ = pool.Close(); } }
}

fn print(win: usize) -> Source {
    let (give, got) = sync_channel(1);
    std::thread::spawn(move || {
        let mut last = None;
        while let Some(new) = printed_window(win) {
            if last.as_ref() != Some(&new) {
                if give.send(new.clone()).is_err() { break; }
                last = Some(new);
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    Source::Printed(got)
}

/// The pictures drawn into, for an area of this size
struct Targets { w: i32, h: i32, all: Target, across: Target, down: Target, back: ID3D11Texture2D }
struct Target { tex: ID3D11Texture2D, to: ID3D11RenderTargetView, from: ID3D11ShaderResourceView }

pub struct Live { dev: ID3D11Device, ctx: ID3D11DeviceContext, rt: IDirect3DDevice, put: ID3D11PixelShader, across: ID3D11PixelShader,
    down: ID3D11PixelShader, over: ID3D11BlendState, shots: Vec<Shot>, targets: Option<Targets>, last: Option<(Vec<Under>, [i32; 4])> }

impl Live {
    pub fn new() -> Result<Live> {
        // also false where there's no capture at all
        if !ApiInformation::IsPropertyPresent(&HSTRING::from("Windows.Graphics.Capture.GraphicsCaptureSession"), &HSTRING::from("IsBorderRequired"))? { return Err(E_FAIL.into()); }
        unsafe {
            let (mut dev, mut ctx) = (None, None);
            D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))?;
            let (dev, ctx): (ID3D11Device, ID3D11DeviceContext) = (dev.ok_or(E_FAIL)?, ctx.ok_or(E_FAIL)?);
            let rt = CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast()?;

            let k = frost_kernel(BEST.frost / 2.0);
            let list = k.iter().map(|v| format!("{v:.9}")).collect::<Vec<_>>().join(",");
            let src = format!("#define R {}\nstatic const float K[] = {{{list}}};\nuint2 size(Texture2D t) {{ uint w, h; t.GetDimensions(w, h); return uint2(w, h); }}\n{HLSL}", k.len() / 2);
            let code = |entry: PCSTR, model: PCSTR| -> Result<Vec<u8>> {
                let mut out = None;
                D3DCompile(src.as_ptr() as _, src.len(), None, None, None, entry, model, 0, 0, &mut out, None)?;
                let b = out.ok_or(E_FAIL)?;
                Ok(std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec())
            };
            let ps = |entry| -> Result<ID3D11PixelShader> {
                let mut p = None;
                dev.CreatePixelShader(&code(entry, s!("ps_5_0"))?, None, Some(&mut p))?;
                Ok(p.ok_or(E_FAIL)?)
            };
            let (put, across, down) = (ps(s!("put"))?, ps(s!("across"))?, ps(s!("down"))?);

            // what's the same for every draw
            let mut vs = None;
            dev.CreateVertexShader(&code(s!("corner"), s!("vs_5_0"))?, None, Some(&mut vs))?;
            ctx.VSSetShader(vs.as_ref(), None);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            let mut linear = None;
            dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ..Default::default() }, Some(&mut linear))?;
            ctx.PSSetSamplers(0, Some(&[linear]));
            // see-through parts (round corners, overlays) show what's under them; the colors come multiplied by their alpha
            let mut blend = D3D11_BLEND_DESC::default();
            blend.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC { BlendEnable: true.into(), SrcBlend: D3D11_BLEND_ONE, DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD, SrcBlendAlpha: D3D11_BLEND_ONE, DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA, BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8 };
            let mut over = None;
            dev.CreateBlendState(&blend, Some(&mut over))?;
            Ok(Live { rt, put, across, down, over: over.ok_or(E_FAIL)?, dev, ctx, shots: vec![], targets: None, last: None })
        }
    }

    fn view(&self, tex: &ID3D11Texture2D) -> Result<ID3D11ShaderResourceView> {
        let mut v = None;
        unsafe { self.dev.CreateShaderResourceView(tex, None, Some(&mut v))?; }
        Ok(v.ok_or(E_FAIL)?)
    }

    fn start(&self, win: usize) -> Result<Shot> {
        unsafe {
            let item: GraphicsCaptureItem = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(HWND(win as _))?;
            let size = item.Size()?;
            // two pictures: one held by us, one for Windows to draw the next into
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&self.rt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
            let session = pool.CreateCaptureSession(&item)?;
            session.SetIsBorderRequired(false)?;
            session.SetIsCursorCaptureEnabled(false)?;
            // as often as a 240 Hz screen shows them; Windows' own limit is 60 a second, which before 24H2 stays
            let _ = session.SetMinUpdateInterval(Duration::from_millis(4).into());
            session.StartCapture()?;
            Ok(Shot { win, from: Source::Capture(pool, session), size, now: None })
        }
    }

    /// Takes the window's newest picture; true if there was a new one
    fn update(&self, shot: &mut Shot) -> Result<bool> {
        let mut new = false;
        let pool = match &shot.from {
            Source::Capture(pool, _) => pool,
            Source::Printed(got) => {
                let Ok((bgra, [l, t, r, b])) = got.try_recv() else { return Ok(false) };
                shot.size = SizeInt32 { Width: r - l, Height: b - t };
                // X: PrintWindow leaves no alpha
                let tex = self.texture(r - l, b - t, DXGI_FORMAT_B8G8R8X8_UNORM, D3D11_USAGE_DEFAULT)?;
                unsafe { self.ctx.UpdateSubresource(&tex, 0, None, bgra.as_ptr() as _, (r - l) as u32 * 4, 0); }
                shot.now = Some((None, self.view(&tex)?));
                return Ok(true);
            }
        };
        while let Ok(f) = pool.TryGetNextFrame() {
            let size = f.ContentSize()?;
            if size != shot.size {  // resized: the pictures have to be too; the next frame has the right size
                shot.size = size;
                shot.now = None;
                drop(f);
                pool.Recreate(&self.rt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
                continue;
            }
            let tex: ID3D11Texture2D = unsafe { f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? };
            shot.now = Some((Some(f), self.view(&tex)?));
            new = true;
        }
        Ok(new)
    }

    fn target(&self, w: i32, h: i32, format: DXGI_FORMAT) -> Result<Target> {
        let tex = self.texture(w, h, format, D3D11_USAGE_DEFAULT)?;
        let mut to = None;
        unsafe { self.dev.CreateRenderTargetView(&tex, None, Some(&mut to))?; }
        Ok(Target { to: to.ok_or(E_FAIL)?, from: self.view(&tex)?, tex })
    }

    fn texture(&self, w: i32, h: i32, format: DXGI_FORMAT, usage: D3D11_USAGE) -> Result<ID3D11Texture2D> {
        let back = usage == D3D11_USAGE_STAGING;
        let mut t = None;
        unsafe {
            self.dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage,
                BindFlags: if back { 0 } else { (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32 },
                CPUAccessFlags: if back { D3D11_CPU_ACCESS_READ.0 as u32 } else { 0 }, MiscFlags: 0 }, None, Some(&mut t))?;
        }
        Ok(t.ok_or(E_FAIL)?)
    }

    fn draw(&self, from: &ID3D11ShaderResourceView, shader: &ID3D11PixelShader, to: &ID3D11RenderTargetView, [x, y, w, h]: [i32; 4]) {
        unsafe {
            self.ctx.PSSetShaderResources(0, Some(&[None]));  // the last draw's target can be this one's source, never both at once
            self.ctx.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
            self.ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: x as f32, TopLeftY: y as f32, Width: w as f32, Height: h as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
            self.ctx.PSSetShader(shader, None);
            self.ctx.PSSetShaderResources(0, Some(&[Some(from.clone())]));
            self.ctx.Draw(3, 0);
        }
    }

    /// `area` of the screen, frosted, without our window; `under`: the windows seen in it, top down. None: as last time.
    pub fn frosted(&mut self, under: Vec<Under>, area: [i32; 4]) -> Result<Option<Frosted>> {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain(|s| under.iter().any(|u| u.0 == s.win));
        let mut new = false;
        for &(win, _) in &under {
            let started = !shots.iter().any(|s| s.win == win);
            if started {
                shots.push(self.start(win).unwrap_or_else(|_| Shot { win, from: print(win), size: SizeInt32::default(), now: None }));
            }
            let shot = shots.iter_mut().find(|s| s.win == win).ok_or(E_FAIL)?;
            new |= self.update(shot)?;
            let asked = Instant::now();
            // its first picture takes a frame or two; one that has none (an invisible helper) is waited for only once
            while started && shot.now.is_none() && asked.elapsed() < Duration::from_millis(100) {
                std::thread::sleep(Duration::from_millis(1));
                new |= self.update(shot)?;
            }
        }
        self.shots = shots;
        let now = (under, area);
        if !new && self.last.as_ref() == Some(&now) { return Ok(None); }

        let (w, h) = (area[2] - area[0], area[3] - area[1]);
        let (hw, hh) = ((w + 1) / 2, (h + 1) / 2);
        if self.targets.as_ref().is_none_or(|t| (t.w, t.h) != (w, h)) {
            self.targets = Some(Targets { w, h, all: self.target(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?, across: self.target(hw, hh, DXGI_FORMAT_R16G16B16A16_FLOAT)?,
                down: self.target(hw, hh, DXGI_FORMAT_R8G8B8A8_UNORM)?, back: self.texture(hw, hh, DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_USAGE_STAGING)? });
        }
        let t = self.targets.as_ref().ok_or(E_FAIL)?;
        unsafe {
            self.ctx.ClearRenderTargetView(&t.all.to, &[0.0, 0.0, 0.0, 1.0]);
            self.ctx.OMSetBlendState(&self.over, None, u32::MAX);
            for &(win, [l, top, ..]) in now.0.iter().rev() {
                let Some(s) = self.shots.iter().find(|s| s.win == win) else { continue };
                let Some((_, pic)) = &s.now else { continue };
                self.draw(pic, &self.put, &t.all.to, [l - area[0], top - area[1], s.size.Width, s.size.Height]);
            }
            self.ctx.OMSetBlendState(None, None, u32::MAX);
            self.draw(&t.all.from, &self.across, &t.across.to, [0, 0, hw, hh]);
            self.draw(&t.across.from, &self.down, &t.down.to, [0, 0, hw, hh]);
            self.ctx.CopyResource(&t.back, &t.down.tex);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&t.back, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let rows = std::slice::from_raw_parts(m.pData as *const u8, m.RowPitch as usize * (hh - 1) as usize + hw as usize * 4);
            let f = Frosted::ready(area[0], area[1], hw as usize, hh as usize, rows.chunks(m.RowPitch as usize).map(|r| &r[..hw as usize * 4]));
            self.ctx.Unmap(&t.back, 0);
            self.last = Some(now);
            Ok(Some(f))
        }
    }
}
