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
        split("start_prehistory")
    }
    if scenario_progress.increased() {
        split(match (scenario_progress.old, scenario_progress.current) {
            (x, 80) if x >= 70 => "prehistory_turn_in_meat_to_elder",
            (x, 240) if x >= 230 => "prehistory_defeat_cavemen",
            (x, 250) if x >= 240 => "prehistory_defeat_zaki_1",
            (x, 291) if x >= 285 => "prehistory_defeat_zaki_2",
            (x, 405) if x >= 383 => "prehistory_defeat_zaki_3",
            _ => "",
        })
    }
    if battle_id.current == 150 && duration_frames_value.changed_from_to(&0, &360) {
        split("prehistory_defeat_oodiioo")
    }
    if scenario_progress.current == 440
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("prehistory_end_split")
    }
}
