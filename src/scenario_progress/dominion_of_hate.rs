use crate::split;
use crate::Chapter;
use asr::string::ArrayCString;
use asr::watcher::Pair;

pub fn check_splits(
    current_chapter: &Pair<i8>,
    scenario_progress: &Pair<i32>,
    map_id: &Pair<ArrayCString<64>>,
    transition_state: &Pair<u32>,
    frame_pointer_value: &Pair<i32>,
    duration_frames_value: &Pair<i32>,
    battle_id: &Pair<i32>,
    battle_last_flowprocessor: &Pair<String>,
) {
    if current_chapter.old == Chapter::Menu as i8 {
        split("start_dominion_of_hate")
    }
    if scenario_progress.increased() {
        split(match scenario_progress.current {
            30 => "dominion_start_not_oersted",
            40 => "dominion_enter_roost",
            1000 => "dominion_oersted_start",
            _ => "",
        })
    }
    if battle_id.current != 0 && battle_last_flowprocessor.changed() {
        split(
            match (
                battle_id.current,
                battle_last_flowprocessor.old.as_str(),
                battle_last_flowprocessor.current.as_str(),
            ) {
                (884, _, "BattleStart_C") => "dominion_enter_odio",
                (884, _, "AppearPureOdio_C") => "dominion_defeat_odio_face",
                (884, "Collapse_C", "BattleEnd_C") => "dominion_defeat_odio",
                (885, _, "BattleStart_SinOdio_C") => "dominion_enter_sin_fight",
                (885, _, "SinOdioEventMiddlePhase") => "dominion_end_sin_phase1",
                (858, _, "Collapse_C") => "dominion_headhunter",
                (861, "Collapse_C", "BattleEnd_08Last_C") => "dominion_jaggedy_jacks",
                (862, _, "Collapse_C") => "dominion_apophisphio",
                (863, _, "Collapse_C") => "dominion_lucretius",
                (864, _, "Collapse_C") => "dominion_death_prophet",
                (865, _, "Collapse_C") => "dominion_headhunter",
                (882, _, "Collapse_C") => "dominion_oersted_defeat_steel_titan",
                _ => "",
            },
        );
    }
    if battle_id.current == 885
        && duration_frames_value.current == 705
        && frame_pointer_value.old != 0
        && frame_pointer_value.current < 60
    {
        split("split_on_sin_odio")
    }

    if scenario_progress.current == 1010 && duration_frames_value.changed_from_to(&0, &321) {
        split("dominion_oersted_armageddon")
    }

    //Various endings (excluding Best End because it doesn't have this screen and also the run is considered done earlier)
    if map_id.current.matches("None") && transition_state.changed_from_to(&4, &0) {
        split(match scenario_progress.current {
            80 => "dominion_never_end",
            110 => "dominion_incomplete_destiny",
            1130 => "dominion_oersted_sad_ending",
            _ => "",
        })
    }
}
