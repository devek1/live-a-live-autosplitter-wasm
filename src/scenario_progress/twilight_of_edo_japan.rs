use crate::split;
use crate::Chapter;
use crate::ChapterData;
use asr::string::ArrayCString;
use asr::watcher::Pair;

// Locations
// 10228295 - outside storehouse
// 10228695 - Inside Storehouse

pub fn check_splits(
    current_chapter: &Pair<i8>,
    scenario_progress: &Pair<i32>,
    chapter_data: &ChapterData,
    map_id: &Pair<ArrayCString<64>>,
    transition_state: &Pair<u32>,
    duration_frames_value: &Pair<i32>,
    battle_id: &Pair<i32>,
) {
    if current_chapter.old == Chapter::Menu as i8 {
        split("start_twilight_of_edo_japan")
    }
    if scenario_progress.increased() {
        split(match scenario_progress.current {
            80 => "twilight_attic_ninja_appears",
            120 => "twilight_defeat_gennai",
            160 => "twilight_defeat_monks",
            _ => "",
        })
    }
    if map_id.old.matches("id.map.07bakuma.050kura.03")
        && map_id.current.matches("id.map.07bakuma.000odecastle.01")
    {
        split(match chapter_data.character_data[0] {
            x if x.level == 6 => "twilight_level_6_storehouse_leave",
            x if x.level == 5 && x.exp >= 56 => "twilight_level_5_storehouse_leave",
            _ => "",
        })
    }
    if duration_frames_value.changed_from_to(&0, &180) {
        split(match battle_id.current {
            532 => "twilight_defeat_shiro",
            533 => "twilight_defeat_gennai",
            534 => "twilight_defeat_musashi",
            530 | 531 => "twilight_defeat_yodogimi",
            540 | 541 => "twilight_defeat_ode_iou",
            537 => "twilight_defeat_hayate",
            _ => "",
        })
    }
    if battle_id.current == 542 && duration_frames_value.changed_from_to(&0, &360) {
        split("twilight_defeat_gamahebi")
    }
    if scenario_progress.current == 280
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("twilight_end_split")
    }
}
