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
        split("start_middle_ages")
    }
    if scenario_progress.increased() {
        split(match scenario_progress.current {
            80 => "middle_ages_streibough_joins",
            100 => "middle_ages_hasshe_house_1",
            110 => "middle_ages_uranus_joins",
            130 => "middle_ages_hasshe_joins",
            250 => "middle_ages_banished",
            270 => "middle_ages_arrested",
            360 => "middle_ages_prison_escape",
            _ => "",
        });
    }
    if battle_id.current == 27 && duration_frames_value.changed_from_to(&0, &122) {
        split("middle_ages_archons_roost_1")
    }
    if battle_id.current == 27 && duration_frames_value.changed_from_to(&0, &347) {
        split("middle_ages_defeat_lord_of_dark")
    }
    if duration_frames_value.changed_from_to(&0, &180) {
        split(match battle_id.current {
            55 => "middle_ages_defeat_claustrophobia",
            56 => "middle_ages_defeat_scotophobia",
            57 => "middle_ages_defeat_acrophobia",
            58 => "middle_ages_defeat_hygrophobia",
            _ => "",
        })
    }
    if battle_id.current == 59 && duration_frames_value.changed_from_to(&0, &360) {
        split("middle_ages_defeat_streibough")
    }
    if scenario_progress.current == 510
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("middle_ages_end_split")
    }
}
