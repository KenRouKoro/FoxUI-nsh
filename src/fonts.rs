//! Original, unmodified WOFF2 faces from FoxUI. NSH 0.9's `font_family`
//! prefers typographic family (name 16) to legacy family (name 1); in
//! particular, Medium is not registered as "IBM Plex Sans SC Medm".
use nsh_core::prelude::*;
use std::sync::{Arc, OnceLock};

pub const SANS: &str = "IBM Plex Sans SC";
pub const MONO: &str = "Departure Mono";

/// Available to the application's third-party notices UI as well as on disk.
pub const FONT_NOTICES: &str = concat!(
    "IBM Plex Sans SC\n",
    include_str!("../fonts/IBMPlexSansSC-LICENSE.txt"),
    "\nDeparture Mono\n",
    include_str!("../fonts/DepartureMono-LICENSE.txt"),
);

// The outline renderer also needs two of the faces. Share the decoded
// sfnt buffers with that consumer instead of decompressing a second copy.
type CachedFace = OnceLock<Result<Arc<Vec<u8>>, String>>;
static DRAW_MONO: CachedFace = OnceLock::new();
static DRAW_SANS: CachedFace = OnceLock::new();
const FACES: &[(&str, &[u8], Option<&CachedFace>)] = &[
    (
        MONO,
        include_bytes!("../fonts/DepartureMono-Regular.woff2"),
        Some(&DRAW_MONO),
    ),
    (
        SANS,
        include_bytes!("../fonts/IBMPlexSansSC-Regular.woff2"),
        None,
    ),
    (
        SANS,
        include_bytes!("../fonts/IBMPlexSansSC-Bold.woff2"),
        Some(&DRAW_SANS),
    ),
    (
        SANS,
        include_bytes!("../fonts/IBMPlexSansSC-Medium.woff2"),
        None,
    ),
    #[cfg(feature = "extra-font-weights")]
    (
        SANS,
        include_bytes!("../fonts/IBMPlexSansSC-Text.woff2"),
        None,
    ),
    #[cfg(feature = "extra-font-weights")]
    (
        SANS,
        include_bytes!("../fonts/IBMPlexSansSC-Light.woff2"),
        None,
    ),
];

fn decode(bytes: &[u8]) -> Result<Vec<u8>, String> {
    nsh_core::font_data(bytes).map(|v| v.into_owned())
}

/// Departure Mono and IBM Plex Sans SC Bold as sfnt for offline renderers.
/// Call on a worker thread: the first use may need to decompress the fonts.
pub fn drawing_fonts() -> impl Iterator<Item = Arc<Vec<u8>>> {
    FACES.iter().filter_map(|&(_, bytes, cache)| {
        cache?
            .get_or_init(|| decode(bytes).map(Arc::new))
            .as_ref()
            .ok()
            .cloned()
    })
}

#[derive(Default)]
struct FontRegistration(bool);

pub(super) fn install() {
    // An NSH global belongs to one engine, not to a window or the process.
    let started = global::<FontRegistration>();
    if started.with_untracked(|v| v.0) {
        return;
    }
    started.set(FontRegistration(true));
    // A surface-setting effect can be disposed before the fonts are ready.
    // Own this finite task for the engine lifetime instead. NSH invalidates
    // measured text as each face arrives, like FoxUI's font-display: swap.
    Owner::detached().run(|| {
        spawn(async {
            for &(family, bytes, cache) in FACES {
                // Expand the large SC files one at a time away from the UI.
                // Giving NSH sfnt bytes avoids decoding WOFF2 again for both
                // the family lookup and the platform's font registration.
                let decoded = blocking(move || match cache {
                    Some(cache) => cache
                        .get_or_init(|| decode(bytes).map(Arc::new))
                        .clone()
                        .map(|font| font.as_ref().clone()),
                    None => decode(bytes),
                })
                .await;
                let result = match decoded {
                    Ok(Ok(data)) => register_font(data).await,
                    Ok(Err(err)) => Err(err),
                    Err(err) => Err(err.to_string()),
                };
                match result {
                    Ok(name) if name == family => (),
                    Ok(name) => eprintln!("FoxUI: expected {family}, registered {name}"),
                    Err(err) => eprintln!("FoxUI: cannot register {family}: {err}"),
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_families_match_nsh_registration() {
        for &(family, bytes, _) in super::FACES {
            assert_eq!(nsh_core::font_family(bytes).unwrap(), family);
        }
    }
}
