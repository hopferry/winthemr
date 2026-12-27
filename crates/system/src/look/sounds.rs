//! Event sounds: a built-in pack, single sounds from the theme, or both.
use super::Context;
use crate::areas::{event_key, SOUND_EVENTS};
use crate::commit::Plan;
use crate::slot::Data;
use std::collections::BTreeMap;
use winthemr_theme::builtin;

pub fn plan(cx: &Context, plan: &mut Plan) {
    let sounds = &cx.theme.sounds;
    if sounds.pack.is_none() && sounds.events.is_empty() {
        return;
    }
    // Only events this Windows knows. That also means a theme cannot use an
    // event name to reach another part of the registry.
    let known = cx.machine.subkeys(SOUND_EVENTS);
    // Event name -> asset, or nothing for silence.
    let mut wanted: BTreeMap<&str, Option<&str>> = BTreeMap::new();

    if let Some(id) = &sounds.pack {
        match builtin::sounds().iter().find(|p| p.id == *id) {
            Some(pack) if pack.silent => wanted.extend(known.iter().map(|e| (e.as_str(), None))),
            Some(pack) => wanted.extend(pack.events.iter().filter_map(|(event, asset)| {
                let event = known.iter().find(|k| k.eq_ignore_ascii_case(event))?;
                Some((event.as_str(), Some(asset.as_str())))
            })),
            None => plan.warn(format!("There is no sound pack called \"{id}\".")),
        }
    }
    for (event, asset) in &sounds.events {
        match known.iter().find(|k| k.eq_ignore_ascii_case(event)) {
            Some(event) => {
                wanted.insert(event, Some(asset));
            }
            None => plan.warn(format!("Windows has no sound event called \"{event}\".")),
        }
    }
    for (event, asset) in wanted {
        let path = match asset {
            Some(asset) => match cx.keep_asset(asset, &["wav"]) {
                Ok(path) => path.to_string_lossy().into_owned(),
                Err(e) => {
                    plan.warn(format!("The sound \"{asset}\" could not be used: {e}."));
                    continue;
                }
            },
            None => String::new(),
        };
        plan.reg(&event_key(event), "", Data::string(&path));
    }
}
