//! The music: the viewer's nation's theme (`assets/audio/music/<nation>/start.ogg`, made for
//! phase 4: docs/art/music.md), looped on the music channel and faded in once the match has a
//! viewer. The battle, victory and defeat themes, and the Industrial Age's, are not made yet.

use std::collections::BTreeSet;

use gizmo::audio::AudioManager;
use gizmo::prelude::*;

/// How long the theme takes to come in, seconds.
const FADE_S: f32 = 4.0;

/// The theme playing: its nation and its sink; and the nations whose theme was looked for.
#[derive(Default)]
pub(super) struct Music {
    playing: Option<(String, u64)>,
    tried: BTreeSet<String>,
}

/// Starts the viewer's nation's theme, the first frame there is one to play.
pub(super) fn update(world: &mut World, music: &mut Music) {
    let Some(nation) = viewer_nation(world) else {
        return;
    };
    if music.playing.as_ref().is_some_and(|(n, _)| *n == nation)
        || !music.tried.insert(nation.clone())
    {
        return;
    }
    let path = crate::data::root().join(format!("assets/audio/music/{nation}/start.ogg"));
    // (a browser's or a phone's packs carry no music yet)
    if !gizmo::core::vfs::exists(&path) {
        tracing::info!(%nation, "no music for this nation here");
        return;
    }
    let Some(mut audio) = world.get_resource_mut::<AudioManager>() else {
        return;
    };
    let name = format!("music/{nation}");
    if let Err(e) = audio.load_sound(&name, &path.to_string_lossy()) {
        tracing::error!(path = %path.display(), %e, "a nation's theme did not load");
        return;
    }
    match audio.crossfade(music.playing.as_ref().map(|(_, id)| *id), &name, FADE_S) {
        Ok(id) => {
            tracing::info!(%nation, "the nation's theme plays");
            music.playing = Some((nation, id));
        }
        Err(e) => tracing::error!(%nation, %e, "a nation's theme did not play"),
    }
}

/// The nation the viewer plays; one who plays no side (a showcase's onlooker) hears the first's.
fn viewer_nation(world: &World) -> Option<String> {
    let viewer = world.get_resource::<crate::view::Viewer>()?.player;
    let nations = world.get_resource::<crate::sim::Nations>()?;
    nations
        .0
        .get(&viewer)
        .or_else(|| nations.0.values().next())
        .cloned()
}
