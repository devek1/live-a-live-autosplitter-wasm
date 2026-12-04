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
        split("start_near_future")
    }

    if scenario_progress.increased() {
        split(match scenario_progress.current {
            110 => "near_future_park",
            280 => "near_future_enter_titan",
            390 => "near_future_dock",
            450 => "near_future_matsu_joins",
            490 => "near_future_robot",
            746 => "near_future_enter_titan_2",
            _ => "",
        })
    }
    if battle_id.current == 240 && duration_frames_value.changed_from_to(&0, &122) {
        split("near_future_enter_inko_fight")
    }
    if battle_id.current == 240 && duration_frames_value.changed_from_to(&0, &360) {
        split("near_future_defeat_inko")
    }
    if scenario_progress.current == 900
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("near_future_end_split")
    }
}
