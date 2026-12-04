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
    if current_chapter.old == Chapter::Menu as i8 {
        split("start_wild_west")
    }
    if scenario_progress.increased() {
        split(match scenario_progress.current {
            40 => "wild_west_defeat_mad_dog_intro",
            70 => "wild_west_defeat_pike",
            100 => "wild_west_begin_ambush_phase",
            180 => "wild_west_end_ambush_phase",
            220 => "wild_west_mad_dog_final",
            _ => "",
        })
    }
    if battle_id.current == 211 && duration_frames_value.changed_from_to(&0, &360) {
        split("wild_west_defeat_o_dio")
    }
    if (scenario_progress.current == 250 || scenario_progress.current == 260)
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("wild_west_end_split")
    }
}
