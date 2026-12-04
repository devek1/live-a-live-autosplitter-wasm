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
    battle_last_flowprocessor: &Pair<String>,
) {
    if current_chapter.old == Chapter::Menu as i8 {
        split("start_imperial_china")
    }
    if scenario_progress.increased() {
        split(match scenario_progress.current {
            1600 => "imperial_china_recruit_all_diciples",
            320 => "imperial_china_training_complete",
            400 => "imperial_china_defeat_sun_tzu_wang",
            490 => "imperial_china_defeat_temple_guards",
            495 => "imperial_china_defeat_courtyard_guards",
            520 => "imperial_china_defeat_table_guards",
            _ => "",
        });
    }
    if battle_last_flowprocessor.old == "Collapse_C"
        && battle_last_flowprocessor.current == "BattleEnd_03Kunfu_C"
    {
        split(match battle_id.current {
            319 => "imperial_china_defeat_su_xi_san_xi",
            320 => "imperial_china_defeat_yi_xi_er_xi",
            321 => "imperial_china_defeat_tong_cha_sha_cha",
            322 => "imperial_china_defeat_pei_cha_nan_cha",
            323 => "imperial_china_defeat_xian_lin_chan",
            _ => "imperial_china_defeat_su_xi_san_xi",
        });
    }
    if battle_id.current == 324 && duration_frames_value.changed_from_to(&0, &180) {
        split("imperial_china_defeat_yi_pei_kou")
    }
    if battle_id.current == 325 && duration_frames_value.changed_from_to(&0, &360) {
        split("imperial_china_defeat_ou_di_wan_lee")
    }
    if scenario_progress.current == 650
        && map_id.current.matches("None")
        && transition_state.changed_from_to(&4, &0)
    {
        split("imperial_china_end_split")
    }
}
