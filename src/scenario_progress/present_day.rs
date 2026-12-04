use crate::split;
use crate::Chapter;
use asr::string::ArrayCString;
use asr::watcher::Pair;

pub fn check_splits(
    current_chapter: &Pair<i8>,
    scenario_progress: &Pair<i32>,
    map_id: &Pair<ArrayCString<64>>,
    transition_state: &Pair<u32>,
    duration_frames_value: &Pair<i32>,
    battle_id: &Pair<i32>,
) {
    // Start Split
    if current_chapter.old == Chapter::Menu as i8 {
        split("start_present_day")
    }
    if duration_frames_value.changed_from_to(&0, &180) {
        split(match battle_id.current {
            701 => "present_day_defeat_tula_han",
            702 => "present_day_defeat_aja",
            703 => "present_day_defeat_max",
            704 => "present_day_defeat_jackie",
            705 => "present_day_defeat_seishi_moribe",
            706 => "present_day_defeat_namkiat",
            _ => "",
        })
    }
    if battle_id.current == 707 && duration_frames_value.changed_from_to(&0, &360) {
        split("present_day_defeat_odie");
    }
    if scenario_progress.current == 0
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("present_day_end_split")
    }
}
