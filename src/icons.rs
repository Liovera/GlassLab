//! More pictures of the time, in sets, each called by file name. An app that uses a set gets all of that set in its exe,
//! and none of the others.
//!   ui.set_icon(glass_lab::icons::VISTA.image("imageres_108.ico", 32).unwrap());
//! `cargo run -p lab -- --shell32` shows them all with their names. Whose they are: docs/icon-credits.md.
//! web/gen/genicons-sets.mjs makes the packs.
use crate::shell32::Pack;

macro_rules! sets {
    ($($(#[$about:meta])* $name:ident $file:literal)*) => {
        $($(#[$about])* pub static $name: Pack = Pack {
            bin: include_bytes!(concat!("icons/", $file, ".bin")), index: include!(concat!("icons/", $file, ".rs")),
        };)*
        /// Every set with its name. Using this puts all of them in the exe
        pub fn sets() -> Vec<(&'static str, &'static Pack)> { vec![$(($file, &$name)),*] }
    };
}

sets! {
    /// Windows Vista's icons, as "imageres_108.ico": system file and resource id
    VISTA "vista"
    /// Windows 7's icons, named the same way
    WINDOWS7 "windows7"
    /// Windows Live Messenger's own pictures, by resource id: buttons, buddies, frames
    MESSENGER "messenger"
    /// MSN Messenger's emoticons: "original/smile.png", "retro/..." and "source/..."
    MSN "msn"
    /// Resource Hacker's toolbars, each a strip of icons
    RESOURCEHACKER "resourcehacker"
    /// Glass Discord logos and bubbles
    DISCORD "discord"
    /// KDE's Crystal icons
    CRYSTAL "crystal"
    /// KDE's Oxygen icons
    OXYGEN "oxygen"
    /// FatCow's Farm-Fresh web icons
    FARMFRESH "farmfresh"
    /// Flags as glossy orbs
    FLAG_ORBS "flag_orbs"
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_picture_loads() {
        // on every core: there are thousands
        let all: Vec<_> = super::sets().into_iter().flat_map(|(set, pack)| pack.names().map(move |n| (set, pack, n))).collect();
        let part = all.len().div_ceil(std::thread::available_parallelism().unwrap().get());
        let bad: Vec<String> = std::thread::scope(|s| {
            let jobs: Vec<_> = all.chunks(part).map(|c| s.spawn(move || c.iter().filter(|(_, pack, n)| {
                pack.image(n, 32).is_none_or(|i| i.size().width == 0 || i.size().height == 0)
            }).map(|(set, _, n)| format!("{set}/{n}")).collect::<Vec<_>>())).collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{} of {} don't load: {bad:#?}", bad.len(), all.len());
    }
}
