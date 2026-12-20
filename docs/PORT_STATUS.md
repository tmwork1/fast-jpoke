# Phase 3 移植状況 (自動生成: `tools/port_status.py`)

単位は jpoke ハンドラ関数。champions = Pokémon Champions の合法な種族・特性・道具・技から到達しうる (判定は tools/port_status.py の doc)。所有と規約は [PHASE3.md](PHASE3.md)。

合法: 種族 370 / 特性 227 / 道具 173 / 技 509。

## ストリーム別

| stream | 関数 | champions | champions 行数 | 移植済 | 移植済 (champions) | Rust ファイル |
|---|---:|---:|---:|---:|---:|---|
| H-ab1 | 207 | 139 | 1282 | 1 | 1 | ability/a.rs, ability/ka.rs, ability/na.rs, ability/ra.rs, ability/sa.rs, ability/wa.rs, ability/ya.rs, ability_paradox.rs |
| H-ab2 | 161 | 126 | 1303 | 0 | 0 | ability/ha.rs, ability/ma.rs, ability/ta.rs |
| H-it | 275 | 174 | 1293 | 1 | 1 | ailment.rs, field.rs, item/a.rs, item/common.rs, item/ha.rs, item/ka.rs, item/ma.rs, item/na.rs, item/ra.rs, item/sa.rs, item/ta.rs, item/ya.rs |
| H-ma1 | 254 | 178 | 1055 | 2 | 2 | move_attack/a.rs, move_attack/ka.rs, move_attack/sa.rs, move_attack/ta.rs |
| H-ma2 | 171 | 124 | 1046 | 1 | 1 | move_attack/ha.rs, move_attack/ma.rs, move_attack/na.rs, move_attack/ra.rs, move_attack/wa.rs, move_attack/ya.rs |
| H-ms1 | 157 | 130 | 1204 | 0 | 0 | move_status/a.rs, move_status/ka.rs, move_status/sa.rs, move_status/ta.rs |
| H-ms2 | 112 | 93 | 1026 | 0 | 0 | move_status/ha.rs, move_status/ma.rs, move_status/na.rs, move_status/ra.rs, move_status/wa.rs, move_status/ya.rs |
| H-vf | 132 | 117 | 1156 | 0 | 0 | volatile.rs |
| lead | 13 | 13 | 121 | 13 | 13 | ability/common.rs, common.rs, move_attack/common.rs |
| P6 | 93 | 76 | 609 | 0 | 0 | lethal/ (Phase 6) |

## 全関数

| stream | Rust ファイル | 関数 | keys | champ | ported | jpoke |
|---|---|---|---:|:-:|:-:|---|
| H-ab1 | ability/a.rs | `アイスボディ_heal` | 1 | ✓ |  | handlers/ability.py:466 |
| H-ab1 | ability/a.rs | `あくしゅう_maybe_flinch` | 1 | ✓ |  | handlers/ability.py:489 |
| H-ab1 | ability/a.rs | `あついしぼう_reduce_fire_ice` | 1 | ✓ |  | handlers/ability.py:509 |
| H-ab1 | ability/a.rs | `あとだし_delay_move_order` | 1 | ✓ |  | handlers/ability.py:516 |
| H-ab1 | ability/a.rs | `アナライズ_boost_power` | 1 | ✓ |  | handlers/ability.py:521 |
| H-ab1 | ability/a.rs | `あまのじゃく_reverse_stat` | 1 | ✓ |  | handlers/ability.py:545 |
| H-ab1 | ability/a.rs | `あめうけざら_heal` | 1 | ✓ |  | handlers/ability.py:550 |
| H-ab1 | ability/a.rs | `あめふらし_activate_weather` | 2 | ✓ |  | handlers/ability.py:564 |
| H-ab1 | ability/a.rs | `アロマベール_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:590 |
| H-ab1 | ability/a.rs | `いかく_lower_foe_atk` | 2 | ✓ | ✓ | handlers/ability.py:596 |
| H-ab1 | ability/a.rs | `いかりのつぼ_max_atk_on_crit` | 1 | ✓ |  | handlers/ability.py:637 |
| H-ab1 | ability/a.rs | `いしあたま_ignore_recoil` | 1 | ✓ |  | handlers/ability.py:648 |
| H-ab1 | ability/a.rs | `いたずらごころ_blocked_by_dark` | 1 | ✓ |  | handlers/ability.py:655 |
| H-ab1 | ability/a.rs | `いたずらごころ_modify_move_priority` | 1 | ✓ |  | handlers/ability.py:671 |
| H-ab1 | ability/a.rs | `うるおいボイス_modify_move_type` | 1 | ✓ |  | handlers/ability.py:773 |
| H-ab1 | ability/a.rs | `うるおいボディ_cure_ailment_in_rain` | 1 | ✓ |  | handlers/ability.py:780 |
| H-ab1 | ability/a.rs | `エアロック_check_weather_enabled` | 1 | ✓ |  | handlers/ability.py:795 |
| H-ab1 | ability/a.rs | `エレキメイカー_activate_terrain` | 2 | ✓ |  | handlers/ability.py:800 |
| H-ab1 | ability/a.rs | `えんかく_nullify_contact` | 1 | ✓ |  | handlers/ability.py:804 |
| H-ab1 | ability/a.rs | `おうごんのからだ_block_status_move` | 1 | ✓ |  | handlers/ability.py:817 |
| H-ab1 | ability/a.rs | `おみとおし_reveal_foe_item` | 1 | ✓ |  | handlers/ability.py:879 |
| H-ab1 | ability/a.rs | `おやこあい_modify_hit_count` | 1 | ✓ |  | handlers/ability.py:912 |
| H-ab1 | ability/a.rs | `おやこあい_reduce_second_damage` | 1 | ✓ |  | handlers/ability.py:925 |
| H-ab1 | ability/ka.rs | `かいりきバサミ_block_A_drop` | 1 | ✓ |  | handlers/ability.py:946 |
| H-ab1 | ability/ka.rs | `かげふみ_check_trapped` | 1 | ✓ |  | handlers/ability.py:976 |
| H-ab1 | ability/ka.rs | `かそく_boost_speed` | 1 | ✓ |  | handlers/ability.py:1046 |
| H-ab1 | ability/ka.rs | `かたいツメ_modify_power` | 1 | ✓ |  | handlers/ability.py:1062 |
| H-ab1 | ability/ka.rs | `かたやぶり_disable_foe_ability` | 1 | ✓ |  | handlers/ability.py:1069 |
| H-ab1 | ability/ka.rs | `かたやぶり_restore_foe_ability` | 1 | ✓ |  | handlers/ability.py:1077 |
| H-ab1 | ability/ka.rs | `かちき_boost_spa_on_stat_drop` | 1 | ✓ |  | handlers/ability.py:1083 |
| H-ab1 | ability/ka.rs | `カブトアーマー_block_crit` | 1 | ✓ |  | handlers/ability.py:1111 |
| H-ab1 | ability/ka.rs | `かるわざ_activate_on_item_lost` | 1 | ✓ |  | handlers/ability.py:1116 |
| H-ab1 | ability/ka.rs | `かるわざ_init_state` | 2 | ✓ |  | handlers/ability.py:1129 |
| H-ab1 | ability/ka.rs | `かるわざ_modify_speed` | 1 | ✓ |  | handlers/ability.py:1145 |
| H-ab1 | ability/ka.rs | `かわりもの_transform_to_opponent` | 1 | ✓ |  | handlers/ability.py:1160 |
| H-ab1 | ability/ka.rs | `かんそうはだ_absorb_water` | 1 | ✓ |  | handlers/ability.py:1202 |
| H-ab1 | ability/ka.rs | `かんそうはだ_change_hp_by_weather` | 1 | ✓ |  | handlers/ability.py:1207 |
| H-ab1 | ability/ka.rs | `かんそうはだ_modify_fire_damage` | 1 | ✓ |  | handlers/ability.py:1231 |
| H-ab1 | ability/ka.rs | `かんろなミツ_lower_foe_evasion` | 1 | ✓ |  | handlers/ability.py:1238 |
| H-ab1 | ability/ka.rs | `がんじょう_block_ohko` | 1 | ✓ |  | handlers/ability.py:1262 |
| H-ab1 | ability/ka.rs | `がんじょう_survive_confusion_damage` | 1 | ✓ |  | handlers/ability.py:1275 |
| H-ab1 | ability/ka.rs | `がんじょう_survive_lethal` | 1 | ✓ |  | handlers/ability.py:1292 |
| H-ab1 | ability/ka.rs | `がんじょうあご_modify_power` | 1 | ✓ |  | handlers/ability.py:1304 |
| H-ab1 | ability/ka.rs | `ききかいひ_switch_on_half_hp` | 1 | ✓ |  | handlers/ability.py:1311 |
| H-ab1 | ability/ka.rs | `きけんよち_warn_threat` | 1 | ✓ |  | handlers/ability.py:1337 |
| H-ab1 | ability/ka.rs | `きずなへんげ_boost_on_ko` | 1 | ✓ |  | handlers/ability.py:1357 |
| H-ab1 | ability/ka.rs | `きもったま_block_intimidate` | 1 | ✓ |  | handlers/ability.py:1367 |
| H-ab1 | ability/ka.rs | `きもったま_ghost_immune_bypass` | 1 | ✓ |  | handlers/ability.py:1374 |
| H-ab1 | ability/ka.rs | `きゅうばん_block_blow` | 1 | ✓ |  | handlers/ability.py:1388 |
| H-ab1 | ability/ka.rs | `きょううん_modify_critical_rank` | 1 | ✓ |  | handlers/ability.py:1394 |
| H-ab1 | ability/ka.rs | `きよめのしお_prevent_ailment` | 1 | ✓ |  | handlers/ability.py:1415 |
| H-ab1 | ability/ka.rs | `きよめのしお_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:1419 |
| H-ab1 | ability/ka.rs | `きよめのしお_reduce_ghost` | 1 | ✓ |  | handlers/ability.py:1423 |
| H-ab1 | ability/ka.rs | `きれあじ_modify_power` | 1 | ✓ |  | handlers/ability.py:1430 |
| H-ab1 | ability/ka.rs | `きんちょうかん_check_nervous` | 1 | ✓ |  | handlers/ability.py:1462 |
| H-ab1 | ability/ka.rs | `ぎたい_change_type` | 3 | ✓ |  | handlers/ability.py:1475 |
| H-ab1 | ability/ka.rs | `ぎゃくじょう_boost_spa_on_half_hp` | 1 | ✓ |  | handlers/ability.py:1497 |
| H-ab1 | ability/ka.rs | `クイックドロウ_maybe_fast_attack` | 1 | ✓ |  | handlers/ability.py:1556 |
| H-ab1 | ability/ka.rs | `くさのけがわ_boost_B` | 1 | ✓ |  | handlers/ability.py:1573 |
| H-ab1 | ability/ka.rs | `くだけるよろい_drop_B_boost_S` | 1 | ✓ |  | handlers/ability.py:1587 |
| H-ab1 | ability/ka.rs | `クリアボディ_block_stat_drop` | 1 | ✓ |  | handlers/ability.py:1603 |
| H-ab1 | ability/ka.rs | `グラスメイカー_activate_terrain` | 2 | ✓ |  | handlers/ability.py:1623 |
| H-ab1 | ability/ka.rs | `こぼれダネ_set_grassy_terrain` | 1 | ✓ |  | handlers/ability.py:1634 |
| H-ab1 | ability/ka.rs | `こんじょう_ignore_burn_penalty` | 1 | ✓ |  | handlers/ability.py:1652 |
| H-ab1 | ability/ka.rs | `こんじょう_modify_atk` | 1 | ✓ |  | handlers/ability.py:1657 |
| H-ab1 | ability/sa.rs | `サイコメイカー_activate_terrain` | 2 | ✓ |  | handlers/ability.py:1725 |
| H-ab1 | ability/sa.rs | `さいせいりょく_heal_on_withdraw` | 1 | ✓ |  | handlers/ability.py:1729 |
| H-ab1 | ability/sa.rs | `さまようたましい_swap_ability_on_contact` | 1 | ✓ |  | handlers/ability.py:1737 |
| H-ab1 | ability/sa.rs | `さめはだ_chip_contact_attacker` | 1 | ✓ |  | handlers/ability.py:1768 |
| H-ab1 | ability/sa.rs | `サンパワー_modify_atk` | 1 | ✓ |  | handlers/ability.py:1773 |
| H-ab1 | ability/sa.rs | `サンパワー_take_sun_damage` | 1 | ✓ |  | handlers/ability.py:1785 |
| H-ab1 | ability/sa.rs | `サーフテール_modify_speed` | 1 | ✓ |  | handlers/ability.py:1798 |
| H-ab1 | ability/sa.rs | `しぜんかいふく_cure_ailment` | 1 | ✓ |  | handlers/ability.py:1805 |
| H-ab1 | ability/sa.rs | `しめりけ_block_explosion_foe` | 1 | ✓ |  | handlers/ability.py:1814 |
| H-ab1 | ability/sa.rs | `しめりけ_block_explosion_self` | 1 | ✓ |  | handlers/ability.py:1827 |
| H-ab1 | ability/sa.rs | `しゅうかく_restore_berry` | 1 | ✓ |  | handlers/ability.py:1840 |
| H-ab1 | ability/sa.rs | `しろのいななき_boost` | 1 | ✓ |  | handlers/ability.py:1880 |
| H-ab1 | ability/sa.rs | `シンクロ_return_ailment` | 1 | ✓ |  | handlers/ability.py:1902 |
| H-ab1 | ability/sa.rs | `しんりょくもうかげきりゅうむしのしらせ_modify_atk` | 1 | ✓ |  | handlers/ability.py:1949 |
| H-ab1 | ability/sa.rs | `じきゅうりょく_boost_B_on_damage_hit` | 1 | ✓ |  | handlers/ability.py:1968 |
| H-ab1 | ability/sa.rs | `じきゅうりょく_boost_B_on_hit` | 1 | ✓ |  | handlers/ability.py:1981 |
| H-ab1 | ability/sa.rs | `じゅうなん_cure_paralysis_on_enable` | 1 | ✓ |  | handlers/ability.py:1995 |
| H-ab1 | ability/sa.rs | `じょおうのいげん_block_priority` | 1 | ✓ |  | handlers/ability.py:2017 |
| H-ab1 | ability/sa.rs | `すいすい_modify_speed` | 1 | ✓ |  | handlers/ability.py:2068 |
| H-ab1 | ability/sa.rs | `すいほう_boost_water` | 1 | ✓ |  | handlers/ability.py:2077 |
| H-ab1 | ability/sa.rs | `すいほう_cure_burn_on_enable` | 1 | ✓ |  | handlers/ability.py:2084 |
| H-ab1 | ability/sa.rs | `すいほう_reduce_fire` | 1 | ✓ |  | handlers/ability.py:2092 |
| H-ab1 | ability/sa.rs | `スイートベール_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:2099 |
| H-ab1 | ability/sa.rs | `スカイスキン_modify_move_type` | 1 | ✓ |  | handlers/ability.py:2139 |
| H-ab1 | ability/sa.rs | `スカイスキン_modify_power` | 1 | ✓ |  | handlers/ability.py:2143 |
| H-ab1 | ability/sa.rs | `スキルリンク_modify_hit_check_each_time` | 1 | ✓ |  | handlers/ability.py:2147 |
| H-ab1 | ability/sa.rs | `スキルリンク_modify_hit_count` | 1 | ✓ |  | handlers/ability.py:2152 |
| H-ab1 | ability/sa.rs | `すじがねいり_bypass_substitute` | 1 | ✓ |  | handlers/ability.py:2159 |
| H-ab1 | ability/sa.rs | `すてみ_boost_power` | 1 | ✓ |  | handlers/ability.py:2164 |
| H-ab1 | ability/sa.rs | `スナイパー_boost_critical` | 1 | ✓ |  | handlers/ability.py:2171 |
| H-ab1 | ability/sa.rs | `すなおこし_activate_weather` | 2 | ✓ |  | handlers/ability.py:2178 |
| H-ab1 | ability/sa.rs | `すなかき_ignore_sandstorm_damage` | 1 | ✓ |  | handlers/ability.py:2182 |
| H-ab1 | ability/sa.rs | `すなかき_modify_speed` | 1 | ✓ |  | handlers/ability.py:2187 |
| H-ab1 | ability/sa.rs | `すながくれ_ignore_sandstorm_damage` | 1 | ✓ |  | handlers/ability.py:2204 |
| H-ab1 | ability/sa.rs | `すながくれ_reduce_accuracy` | 1 | ✓ |  | handlers/ability.py:2209 |
| H-ab1 | ability/sa.rs | `すなのちから_ignore_sandstorm_damage` | 1 | ✓ |  | handlers/ability.py:2223 |
| H-ab1 | ability/sa.rs | `すなのちから_modify_power` | 1 | ✓ |  | handlers/ability.py:2228 |
| H-ab1 | ability/sa.rs | `すなはき_set_sandstorm` | 1 | ✓ |  | handlers/ability.py:2238 |
| H-ab1 | ability/sa.rs | `すりぬけ_bypass_screen` | 1 | ✓ |  | handlers/ability.py:2252 |
| H-ab1 | ability/sa.rs | `すりぬけ_bypass_status_guard` | 1 | ✓ |  | handlers/ability.py:2257 |
| H-ab1 | ability/sa.rs | `すりぬけ_bypass_substitute` | 1 | ✓ |  | handlers/ability.py:2262 |
| H-ab1 | ability/sa.rs | `するどいめ_block_ACC_drop` | 1 | ✓ |  | handlers/ability.py:2267 |
| H-ab1 | ability/sa.rs | `するどいめ_ignore_evasion` | 1 | ✓ |  | handlers/ability.py:2273 |
| H-ab1 | ability/sa.rs | `スロースタート_modify_atk` | 1 | ✓ |  | handlers/ability.py:2279 |
| H-ab1 | ability/sa.rs | `スロースタート_modify_speed` | 1 | ✓ |  | handlers/ability.py:2289 |
| H-ab1 | ability/sa.rs | `スロースタート_start` | 2 | ✓ |  | handlers/ability.py:2296 |
| H-ab1 | ability/sa.rs | `スロースタート_tick` | 1 | ✓ |  | handlers/ability.py:2303 |
| H-ab1 | ability/sa.rs | `せいぎのこころ_boost_atk_on_dark` | 1 | ✓ |  | handlers/ability.py:2347 |
| H-ab1 | ability/sa.rs | `せいしんりょく_block_intimidate` | 1 | ✓ |  | handlers/ability.py:2357 |
| H-ab1 | ability/sa.rs | `せいしんりょく_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:2365 |
| H-ab1 | ability/sa.rs | `せいでんき_maybe_paralyze_attacker` | 1 | ✓ |  | handlers/ability.py:2369 |
| H-ab1 | ability/sa.rs | `そうしょく_absorb_grass` | 1 | ✓ |  | handlers/ability.py:2400 |
| H-ab1 | ability/sa.rs | `そうだいしょう_announce_on_entry` | 2 | ✓ |  | handlers/ability.py:2405 |
| H-ab1 | ability/sa.rs | `そうだいしょう_modify_power` | 1 | ✓ |  | handlers/ability.py:2423 |
| H-ab1 | ability/na.rs | `にげあし_ignore_trapped` | 1 | ✓ |  | handlers/ability.py:3072 |
| H-ab1 | ability/na.rs | `ぬめぬめ_lower_spd_on_contact` | 1 | ✓ |  | handlers/ability.py:3080 |
| H-ab1 | ability/na.rs | `ねつこうかん_boost_atk_on_fire` | 1 | ✓ |  | handlers/ability.py:3092 |
| H-ab1 | ability/na.rs | `ねつこうかん_cure_burn_on_enable` | 1 | ✓ |  | handlers/ability.py:3109 |
| H-ab1 | ability/na.rs | `ねんちゃく_prevent_item_change` | 1 | ✓ |  | handlers/ability.py:3127 |
| H-ab1 | ability/na.rs | `のろわれボディ_maybe_disable_move` | 1 | ✓ |  | handlers/ability.py:3143 |
| H-ab1 | ability/na.rs | `ノーガード_guarantee_hit` | 2 | ✓ |  | handlers/ability.py:3161 |
| H-ab1 | ability/ya.rs | `やるき_cure_sleep_on_enable` | 2 | ✓ |  | handlers/ability.py:4597 |
| H-ab1 | ability/ya.rs | `やるき_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:4613 |
| H-ab1 | ability/ya.rs | `ゆうばく_damage_attacker_on_ko` | 1 | ✓ |  | handlers/ability.py:4617 |
| H-ab1 | ability/ya.rs | `ゆきかき_boost_speed` | 1 | ✓ |  | handlers/ability.py:4639 |
| H-ab1 | ability/ya.rs | `ゆきがくれ_reduce_accuracy` | 1 | ✓ |  | handlers/ability.py:4646 |
| H-ab1 | ability/ya.rs | `ゆきふらし_activate_weather` | 2 | ✓ |  | handlers/ability.py:4660 |
| H-ab1 | ability/ya.rs | `ようりょくそ_boost_speed` | 1 | ✓ |  | handlers/ability.py:4664 |
| H-ab1 | ability/ya.rs | `よちむ_reveal_strongest_move` | 1 | ✓ |  | handlers/ability.py:4733 |
| H-ab1 | ability/ya.rs | `よびみず_absorb_water` | 1 | ✓ |  | handlers/ability.py:4761 |
| H-ab1 | ability/ra.rs | `りゅうのあぎと_modify_atk` | 1 | ✓ |  | handlers/ability.py:4826 |
| H-ab1 | ability/ra.rs | `りんぷん_block_secondary_chance` | 1 | ✓ |  | handlers/ability.py:4831 |
| H-ab1 | ability/ra.rs | `リーフガード_prevent_ailment` | 1 | ✓ |  | handlers/ability.py:4852 |
| H-ab1 | ability/wa.rs | `わるいてぐせ_steal_item` | 1 | ✓ |  | handlers/ability.py:4948 |
| H-ab1 | ability/a.rs | `ARシステム_apply_type` | 1 |  |  | handlers/ability.py:415 |
| H-ab1 | ability/a.rs | `ARシステム_prevent_item_change` | 1 |  |  | handlers/ability.py:420 |
| H-ab1 | ability/a.rs | `アイスフェイス_block_physical` | 1 |  |  | handlers/ability.py:432 |
| H-ab1 | ability/a.rs | `アイスフェイス_restore_on_snow` | 1 |  |  | handlers/ability.py:446 |
| H-ab1 | ability/a.rs | `アイスフェイス_restore_on_switch_in` | 1 |  |  | handlers/ability.py:456 |
| H-ab1 | ability/a.rs | `ありじごく_check_trapped` | 1 |  |  | handlers/ability.py:568 |
| H-ab1 | ability/a.rs | `いかりのこうら_boost_on_half_hp` | 1 |  |  | handlers/ability.py:607 |
| H-ab1 | ability/a.rs | `いろめがね_boost_ineffective` | 1 |  |  | handlers/ability.py:678 |
| H-ab1 | ability/a.rs | `いわはこび_modify_atk` | 1 |  |  | handlers/ability.py:685 |
| H-ab1 | ability/a.rs | `うのミサイル_load_prey` | 1 |  |  | handlers/ability.py:697 |
| H-ab1 | ability/a.rs | `うのミサイル_load_prey_on_charge` | 1 |  |  | handlers/ability.py:716 |
| H-ab1 | ability/a.rs | `うのミサイル_revert_form` | 1 |  |  | handlers/ability.py:737 |
| H-ab1 | ability/a.rs | `うのミサイル_spit_out_prey` | 1 |  |  | handlers/ability.py:745 |
| H-ab1 | ability/a.rs | `おどりこ_copy_dance_move` | 1 |  |  | handlers/ability.py:837 |
| H-ab1 | ability/a.rs | `おもかげやどし_boost_stat` | 3 |  |  | handlers/ability.py:895 |
| H-ab1 | ability/a.rs | `おわりのだいち_activate_weather` | 2 |  |  | handlers/ability.py:938 |
| H-ab1 | ability/a.rs | `おわりのだいち_deactivate_strong_weather` | 2 |  |  | handlers/ability.py:942 |
| H-ab1 | ability/ka.rs | `かがくへんかガス_disable_foe_ability` | 2 |  |  | handlers/ability.py:952 |
| H-ab1 | ability/ka.rs | `かがくへんかガス_disable_new_foe` | 1 |  |  | handlers/ability.py:961 |
| H-ab1 | ability/ka.rs | `かがくへんかガス_gas_deactivate` | 2 |  |  | handlers/ability.py:969 |
| H-ab1 | ability/ka.rs | `かぜのり_absorb_wind` | 1 |  |  | handlers/ability.py:998 |
| H-ab1 | ability/ka.rs | `かぜのり_boost_atk_in_tailwind` | 1 |  |  | handlers/ability.py:1017 |
| H-ab1 | ability/ka.rs | `かぜのり_boost_atk_on_tailwind_start` | 1 |  |  | handlers/ability.py:1030 |
| H-ab1 | ability/ka.rs | `カーリーヘアー_lower_spd_on_contact` | 1 |  |  | handlers/ability.py:1254 |
| H-ab1 | ability/ka.rs | `きんしのちから_delay_status_move` | 1 |  |  | handlers/ability.py:1437 |
| H-ab1 | ability/ka.rs | `きんしのちから_disable_foe_ability` | 1 |  |  | handlers/ability.py:1444 |
| H-ab1 | ability/ka.rs | `きんしのちから_restore_foe_ability` | 1 |  |  | handlers/ability.py:1454 |
| H-ab1 | ability/ka.rs | `ぎょぐん_enter_school_form` | 1 |  |  | handlers/ability.py:1526 |
| H-ab1 | ability/ka.rs | `ぎょぐん_update_form` | 1 |  |  | handlers/ability.py:1539 |
| H-ab1 | ability/ka.rs | `くろのいななき_boost` | 1 |  |  | handlers/ability.py:1618 |
| H-ab1 | ability/ka.rs | `こおりのりんぷん_reduce_special_damage` | 1 |  |  | handlers/ability.py:1627 |
| H-ab1 | ability/ka.rs | `こんがりボディ_absorb_fire` | 1 |  |  | handlers/ability.py:1648 |
| H-ab1 | ability/ka.rs | `ごりむちゅう_lock_move` | 2 |  |  | handlers/ability.py:1672 |
| H-ab1 | ability/ka.rs | `ごりむちゅう_modify_atk` | 1 |  |  | handlers/ability.py:1698 |
| H-ab1 | ability/ka.rs | `ごりむちゅう_restrict_commands` | 1 |  |  | handlers/ability.py:1705 |
| H-ab1 | ability/sa.rs | `しょうりのほし_modify_accuracy` | 1 |  |  | handlers/ability.py:1870 |
| H-ab1 | ability/sa.rs | `しんがん_ghost_immune_bypass` | 1 |  |  | handlers/ability.py:1885 |
| H-ab1 | ability/sa.rs | `シンプル_modify_stat_delta` | 1 |  |  | handlers/ability.py:1926 |
| H-ab1 | ability/sa.rs | `じょうききかん_max_boost_speed` | 1 |  |  | handlers/ability.py:2003 |
| H-ab1 | ability/sa.rs | `じりょく_check_trapped` | 1 |  |  | handlers/ability.py:2037 |
| H-ab1 | ability/sa.rs | `じんばいったい_boost` | 1 |  |  | handlers/ability.py:2060 |
| H-ab1 | ability/sa.rs | `スワームチェンジ_form_change_on_low_hp` | 1 |  |  | handlers/ability.py:2317 |
| H-ab1 | ability/sa.rs | `スワームチェンジ_revert_form_on_faint` | 1 |  |  | handlers/ability.py:2330 |
| H-ab1 | ability/sa.rs | `ぜったいねむり_switch_in` | 2 |  |  | handlers/ability.py:2374 |
| H-ab1 | ability/sa.rs | `ゼロフォーミング_clear_field` | 1 |  |  | handlers/ability.py:2384 |
| H-ab1 | ability/sa.rs | `ソウルハート_boost_spa_on_faint` | 1 |  |  | handlers/ability.py:2432 |
| H-ab1 | ability/sa.rs | `ソウルハート_boost_spa_on_ko` | 1 |  |  | handlers/ability.py:2450 |
| H-ab1 | ability/na.rs | `ナイトメア_damage_sleeping_foe` | 1 |  |  | handlers/ability.py:3040 |
| H-ab1 | ability/na.rs | `なまけ_init` | 2 |  |  | handlers/ability.py:3052 |
| H-ab1 | ability/na.rs | `なまけ_try_action` | 1 |  |  | handlers/ability.py:3058 |
| H-ab1 | ability/na.rs | `ねつぼうそう_modify_power` | 1 |  |  | handlers/ability.py:3117 |
| H-ab1 | ability/na.rs | `ノーマルスキン_boost_power` | 1 |  |  | handlers/ability.py:3177 |
| H-ab1 | ability/na.rs | `ノーマルスキン_modify_move_type` | 1 |  |  | handlers/ability.py:3184 |
| H-ab1 | ability/ya.rs | `よわき_modify_atk` | 1 |  |  | handlers/ability.py:4766 |
| H-ab1 | ability/ra.rs | `リミットシールド_enter_meteor_form` | 1 |  |  | handlers/ability.py:4779 |
| H-ab1 | ability/ra.rs | `リミットシールド_prevent_ailment` | 1 |  |  | handlers/ability.py:4790 |
| H-ab1 | ability/ra.rs | `リミットシールド_prevent_drowsy` | 1 |  |  | handlers/ability.py:4797 |
| H-ab1 | ability/ra.rs | `リミットシールド_revert_form` | 1 |  |  | handlers/ability.py:4804 |
| H-ab1 | ability/ra.rs | `リミットシールド_update_form` | 1 |  |  | handlers/ability.py:4812 |
| H-ab1 | ability/wa.rs | `わざわいのうつわ_reduce_C` | 1 |  |  | handlers/ability.py:4860 |
| H-ab1 | ability/wa.rs | `わざわいのおふだ_reduce_A` | 1 |  |  | handlers/ability.py:4891 |
| H-ab1 | ability/wa.rs | `わざわいのたま_reduce_D` | 1 |  |  | handlers/ability.py:4903 |
| H-ab1 | ability/wa.rs | `わざわいのつるぎ_reduce_B` | 1 |  |  | handlers/ability.py:4921 |
| H-ab1 | ability/wa.rs | `わたげ_lower_spd_on_hit` | 1 |  |  | handlers/ability.py:4933 |
| H-ab1 | ability_paradox.rs | `refresh_paradox_charge_state` | 3 |  |  | handlers/ability_paradox.py:75 |
| H-ab1 | ability_paradox.rs | `modify_speed` | 1 |  |  | handlers/ability_paradox.py:123 |
| H-ab1 | ability_paradox.rs | `apply_atk_modifier` | 1 |  |  | handlers/ability_paradox.py:131 |
| H-ab1 | ability_paradox.rs | `apply_def_modifier` | 1 |  |  | handlers/ability_paradox.py:154 |
| H-ab2 | ability/ta.rs | `たいねつ_reduce_burn_damage` | 1 | ✓ |  | handlers/ability.py:2467 |
| H-ab2 | ability/ta.rs | `たいねつ_reduce_fire` | 1 | ✓ |  | handlers/ability.py:2474 |
| H-ab2 | ability/ta.rs | `ダウンロード_raise_stat` | 1 | ✓ |  | handlers/ability.py:2486 |
| H-ab2 | ability/ta.rs | `だっぴ_cure_ailment` | 1 | ✓ |  | handlers/ability.py:2511 |
| H-ab2 | ability/ta.rs | `ちからずく_boost` | 1 | ✓ |  | handlers/ability.py:2579 |
| H-ab2 | ability/ta.rs | `ちからずく_disable_secondary_effect` | 1 | ✓ |  | handlers/ability.py:2586 |
| H-ab2 | ability/ta.rs | `ちからもち_boost_physical` | 1 | ✓ |  | handlers/ability.py:2593 |
| H-ab2 | ability/ta.rs | `ちくでん_absorb_electric` | 1 | ✓ |  | handlers/ability.py:2607 |
| H-ab2 | ability/ta.rs | `ちどりあし_reduce_accuracy` | 1 | ✓ |  | handlers/ability.py:2612 |
| H-ab2 | ability/ta.rs | `ちょすい_absorb_water` | 1 | ✓ |  | handlers/ability.py:2622 |
| H-ab2 | ability/ta.rs | `てきおうりょく_modify_stab` | 1 | ✓ |  | handlers/ability.py:2627 |
| H-ab2 | ability/ta.rs | `テクニシャン_boost_power` | 1 | ✓ |  | handlers/ability.py:2653 |
| H-ab2 | ability/ta.rs | `てつのこぶし_modify_power` | 1 | ✓ |  | handlers/ability.py:2680 |
| H-ab2 | ability/ta.rs | `てんきや_sync_form` | 3 | ✓ |  | handlers/ability.py:2702 |
| H-ab2 | ability/ta.rs | `てんねん_ignore_accuracy` | 1 | ✓ |  | handlers/ability.py:2723 |
| H-ab2 | ability/ta.rs | `てんねん_ignore_evasion` | 1 | ✓ |  | handlers/ability.py:2729 |
| H-ab2 | ability/ta.rs | `てんねん_ignore_rank` | 2 | ✓ |  | handlers/ability.py:2735 |
| H-ab2 | ability/ta.rs | `でんきエンジン_absorb_electric` | 1 | ✓ |  | handlers/ability.py:2753 |
| H-ab2 | ability/ta.rs | `でんきにかえる_charge_on_hit` | 1 | ✓ |  | handlers/ability.py:2758 |
| H-ab2 | ability/ta.rs | `でんきにかえる_charge_on_zero_damage` | 1 | ✓ |  | handlers/ability.py:2774 |
| H-ab2 | ability/ta.rs | `とうそうしん_modify_power` | 1 | ✓ |  | handlers/ability.py:2789 |
| H-ab2 | ability/ta.rs | `とくじょう_boost_C` | 2 | ✓ |  | handlers/ability.py:2808 |
| H-ab2 | ability/ta.rs | `とびだすなかみ_retaliate_on_ko` | 1 | ✓ |  | handlers/ability.py:2820 |
| H-ab2 | ability/ta.rs | `とびだすなかみ_save_hp` | 1 | ✓ |  | handlers/ability.py:2838 |
| H-ab2 | ability/ta.rs | `とびだすハバネロ_burn_attacker` | 1 | ✓ |  | handlers/ability.py:2844 |
| H-ab2 | ability/ta.rs | `トランジスタ_modify_atk` | 1 | ✓ |  | handlers/ability.py:2860 |
| H-ab2 | ability/ta.rs | `トレース_copy_ability` | 2 | ✓ |  | handlers/ability.py:2893 |
| H-ab2 | ability/ta.rs | `トレース_copy_ability_on_foe_change` | 2 | ✓ |  | handlers/ability.py:2900 |
| H-ab2 | ability/ta.rs | `どくげしょう_set_toxic_spikes` | 1 | ✓ |  | handlers/ability.py:2929 |
| H-ab2 | ability/ta.rs | `どくしゅ_maybe_poison_on_contact` | 1 | ✓ |  | handlers/ability.py:2946 |
| H-ab2 | ability/ta.rs | `どくのトゲ_maybe_poison_attacker` | 1 | ✓ |  | handlers/ability.py:2987 |
| H-ab2 | ability/ta.rs | `どくぼうそう_modify_power` | 1 | ✓ |  | handlers/ability.py:2998 |
| H-ab2 | ability/ta.rs | `どしょく_absorb_ground` | 1 | ✓ |  | handlers/ability.py:3008 |
| H-ab2 | ability/ta.rs | `ドラゴンスキン_modify_move_type` | 1 | ✓ |  | handlers/ability.py:3013 |
| H-ab2 | ability/ta.rs | `ドラゴンスキン_modify_power` | 1 | ✓ |  | handlers/ability.py:3017 |
| H-ab2 | ability/ta.rs | `どんかん_block_intimidate` | 1 | ✓ |  | handlers/ability.py:3021 |
| H-ab2 | ability/ta.rs | `どんかん_cure_volatile_on_enable` | 1 | ✓ |  | handlers/ability.py:3028 |
| H-ab2 | ability/ta.rs | `どんかん_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:3036 |
| H-ab2 | ability/ha.rs | `はがねのせいしん_modify_power` | 1 | ✓ |  | handlers/ability.py:3196 |
| H-ab2 | ability/ha.rs | `はっこう_block_acc_drop` | 1 | ✓ |  | handlers/ability.py:3209 |
| H-ab2 | ability/ha.rs | `はっこう_ignore_evasion` | 1 | ✓ |  | handlers/ability.py:3215 |
| H-ab2 | ability/ha.rs | `はとむね_block_B_drop` | 1 | ✓ |  | handlers/ability.py:3221 |
| H-ab2 | ability/ha.rs | `はどうのぼうご_reduce_damage` | 1 | ✓ |  | handlers/ability.py:3227 |
| H-ab2 | ability/ha.rs | `はやあし_modify_speed` | 1 | ✓ |  | handlers/ability.py:3248 |
| H-ab2 | ability/ha.rs | `はやおき_extra_decrement` | 1 | ✓ |  | handlers/ability.py:3269 |
| H-ab2 | ability/ha.rs | `はやてのつばさ_modify_priority` | 1 | ✓ |  | handlers/ability.py:3295 |
| H-ab2 | ability/ha.rs | `はらぺこスイッチ_on_switch_out` | 1 | ✓ |  | handlers/ability.py:3306 |
| H-ab2 | ability/ha.rs | `はらぺこスイッチ_on_turn_end` | 1 | ✓ |  | handlers/ability.py:3322 |
| H-ab2 | ability/ha.rs | `はりきり_modify_accuracy` | 1 | ✓ |  | handlers/ability.py:3332 |
| H-ab2 | ability/ha.rs | `はりきり_modify_atk` | 1 | ✓ |  | handlers/ability.py:3347 |
| H-ab2 | ability/ha.rs | `はりこみ_modify_atk` | 1 | ✓ |  | handlers/ability.py:3354 |
| H-ab2 | ability/ha.rs | `はんすう_on_turn_end` | 1 | ✓ |  | handlers/ability.py:3370 |
| H-ab2 | ability/ha.rs | `はんすう_start_counter` | 1 | ✓ |  | handlers/ability.py:3411 |
| H-ab2 | ability/ha.rs | `ハードロック_reduce_effective` | 1 | ✓ |  | handlers/ability.py:3422 |
| H-ab2 | ability/ha.rs | `ばけのかわ_block_confusion_damage` | 1 | ✓ |  | handlers/ability.py:3429 |
| H-ab2 | ability/ha.rs | `ばけのかわ_block_damage` | 1 | ✓ |  | handlers/ability.py:3450 |
| H-ab2 | ability/ha.rs | `バトルスイッチ_change_form` | 1 | ✓ |  | handlers/ability.py:3463 |
| H-ab2 | ability/ha.rs | `バトルスイッチ_revert_form` | 1 | ✓ |  | handlers/ability.py:3478 |
| H-ab2 | ability/ha.rs | `バリアフリー_remove_screens` | 1 | ✓ |  | handlers/ability.py:3489 |
| H-ab2 | ability/ha.rs | `ばんけん_block_blow` | 1 | ✓ |  | handlers/ability.py:3502 |
| H-ab2 | ability/ha.rs | `ばんけん_boost_atk_on_intimidate` | 1 | ✓ |  | handlers/ability.py:3514 |
| H-ab2 | ability/ha.rs | `パンクロック_modify_power` | 1 | ✓ |  | handlers/ability.py:3537 |
| H-ab2 | ability/ha.rs | `パンクロック_reduce_damage` | 1 | ✓ |  | handlers/ability.py:3544 |
| H-ab2 | ability/ha.rs | `ひでり_activate_weather` | 2 | ✓ |  | handlers/ability.py:3554 |
| H-ab2 | ability/ha.rs | `ひとでなし_modify_critical_rank` | 1 | ✓ |  | handlers/ability.py:3558 |
| H-ab2 | ability/ha.rs | `ひらいしん_absorb_electric` | 1 | ✓ |  | handlers/ability.py:3584 |
| H-ab2 | ability/ha.rs | `びびり_boost_spd_on_fear_move` | 1 | ✓ |  | handlers/ability.py:3596 |
| H-ab2 | ability/ha.rs | `びびり_boost_spd_on_intimidate` | 1 | ✓ |  | handlers/ability.py:3606 |
| H-ab2 | ability/ha.rs | `びんじょう_copy_stat_rise` | 1 | ✓ |  | handlers/ability.py:3629 |
| H-ab2 | ability/ha.rs | `ビーストブースト_boost_best_stat_on_ko` | 1 | ✓ |  | handlers/ability.py:3652 |
| H-ab2 | ability/ha.rs | `ファーコート_boost_B` | 1 | ✓ |  | handlers/ability.py:3668 |
| H-ab2 | ability/ha.rs | `フェアリースキン_modify_move_type` | 1 | ✓ |  | handlers/ability.py:3724 |
| H-ab2 | ability/ha.rs | `フェアリースキン_modify_power` | 1 | ✓ |  | handlers/ability.py:3728 |
| H-ab2 | ability/ha.rs | `ふかしのこぶし_bypass_protect` | 1 | ✓ |  | handlers/ability.py:3732 |
| H-ab2 | ability/ha.rs | `ふかしのこぶし_reduce_damage` | 1 | ✓ |  | handlers/ability.py:3739 |
| H-ab2 | ability/ha.rs | `ふくがん_boost_accuracy` | 1 | ✓ |  | handlers/ability.py:3750 |
| H-ab2 | ability/ha.rs | `ふくつのこころ_boost_spd_on_flinch` | 1 | ✓ |  | handlers/ability.py:3760 |
| H-ab2 | ability/ha.rs | `ふしぎなうろこ_boost_B` | 1 | ✓ |  | handlers/ability.py:3785 |
| H-ab2 | ability/ha.rs | `ふみん_cure_sleep_on_enable` | 2 | ✓ |  | handlers/ability.py:3835 |
| H-ab2 | ability/ha.rs | `ふみん_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:3855 |
| H-ab2 | ability/ha.rs | `ふゆう_float` | 1 | ✓ |  | handlers/ability.py:3859 |
| H-ab2 | ability/ha.rs | `フラワーベール_prevent_ailment` | 1 | ✓ |  | handlers/ability.py:3888 |
| H-ab2 | ability/ha.rs | `フラワーベール_prevent_stat_drop` | 1 | ✓ |  | handlers/ability.py:3896 |
| H-ab2 | ability/ha.rs | `フラワーベール_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:3911 |
| H-ab2 | ability/ha.rs | `フリーズスキン_modify_move_type` | 1 | ✓ |  | handlers/ability.py:3919 |
| H-ab2 | ability/ha.rs | `フリーズスキン_modify_power` | 1 | ✓ |  | handlers/ability.py:3923 |
| H-ab2 | ability/ha.rs | `ぶきよう_disable_item` | 2 | ✓ |  | handlers/ability.py:3927 |
| H-ab2 | ability/ha.rs | `ぶきよう_enable_item` | 1 | ✓ |  | handlers/ability.py:3932 |
| H-ab2 | ability/ha.rs | `プレッシャー_announce` | 1 | ✓ |  | handlers/ability.py:3944 |
| H-ab2 | ability/ha.rs | `プレッシャー_extra_pp` | 1 | ✓ |  | handlers/ability.py:3950 |
| H-ab2 | ability/ha.rs | `ヘドロえき_reverse_drain` | 1 | ✓ |  | handlers/ability.py:3972 |
| H-ab2 | ability/ha.rs | `へんげんじざい_change_type` | 1 | ✓ |  | handlers/ability.py:3981 |
| H-ab2 | ability/ha.rs | `へんしょく_copy_move_type` | 1 | ✓ |  | handlers/ability.py:4004 |
| H-ab2 | ability/ha.rs | `ほうし_maybe_inflict_ailment_on_contact` | 1 | ✓ |  | handlers/ability.py:4029 |
| H-ab2 | ability/ha.rs | `ほおぶくろ_heal_on_berry_consumed` | 1 | ✓ |  | handlers/ability.py:4051 |
| H-ab2 | ability/ha.rs | `ほのおのからだ_maybe_burn_attacker` | 1 | ✓ |  | handlers/ability.py:4072 |
| H-ab2 | ability/ha.rs | `ほのおのたてがみ_modify_atk` | 1 | ✓ |  | handlers/ability.py:4083 |
| H-ab2 | ability/ha.rs | `ぼうおん_block_sound` | 1 | ✓ |  | handlers/ability.py:4115 |
| H-ab2 | ability/ha.rs | `ぼうじん_block_powder` | 1 | ✓ |  | handlers/ability.py:4140 |
| H-ab2 | ability/ha.rs | `ぼうじん_block_sandstorm_damage` | 1 | ✓ |  | handlers/ability.py:4154 |
| H-ab2 | ability/ha.rs | `ぼうだん_block_bullet` | 1 | ✓ |  | handlers/ability.py:4159 |
| H-ab2 | ability/ha.rs | `ポイズンヒール_modify_poison_damage` | 1 | ✓ |  | handlers/ability.py:4173 |
| H-ab2 | ability/ma.rs | `マイティチェンジ_change_form` | 1 | ✓ |  | handlers/ability.py:4180 |
| H-ab2 | ability/ma.rs | `マイペース_block_intimidate` | 1 | ✓ |  | handlers/ability.py:4189 |
| H-ab2 | ability/ma.rs | `マイペース_cure_confusion_on_enable` | 1 | ✓ |  | handlers/ability.py:4196 |
| H-ab2 | ability/ma.rs | `マイペース_prevent_volatile` | 1 | ✓ |  | handlers/ability.py:4204 |
| H-ab2 | ability/ma.rs | `マグマのよろい_cure_freeze_on_enable` | 1 | ✓ |  | handlers/ability.py:4208 |
| H-ab2 | ability/ma.rs | `まけんき_boost_atk_on_stat_drop` | 1 | ✓ |  | handlers/ability.py:4216 |
| H-ab2 | ability/ma.rs | `マジシャン_steal_item` | 1 | ✓ |  | handlers/ability.py:4252 |
| H-ab2 | ability/ma.rs | `マジックガード_ignore_damage` | 1 | ✓ |  | handlers/ability.py:4263 |
| H-ab2 | ability/ma.rs | `マジックミラー_reflect` | 1 | ✓ |  | handlers/ability.py:4271 |
| H-ab2 | ability/ma.rs | `マルチスケイル_reduce_damage` | 1 | ✓ |  | handlers/ability.py:4279 |
| H-ab2 | ability/ma.rs | `ミイラ_overwrite_attacker_ability` | 1 | ✓ |  | handlers/ability.py:4337 |
| H-ab2 | ability/ma.rs | `みずがため_boost_B_on_water` | 1 | ✓ |  | handlers/ability.py:4348 |
| H-ab2 | ability/ma.rs | `みずのベール_cure_burn_on_enable` | 2 | ✓ |  | handlers/ability.py:4358 |
| H-ab2 | ability/ma.rs | `ミラーアーマー_reflect_stat_drop` | 1 | ✓ |  | handlers/ability.py:4378 |
| H-ab2 | ability/ma.rs | `ムラっけ_boost_stats` | 1 | ✓ |  | handlers/ability.py:4407 |
| H-ab2 | ability/ma.rs | `メガソーラー_activate` | 1 | ✓ |  | handlers/ability.py:4430 |
| H-ab2 | ability/ma.rs | `メガソーラー_deactivate` | 1 | ✓ |  | handlers/ability.py:4466 |
| H-ab2 | ability/ma.rs | `メガソーラー_force_weather_enabled` | 1 | ✓ |  | handlers/ability.py:4508 |
| H-ab2 | ability/ma.rs | `メガランチャー_modify_power` | 1 | ✓ |  | handlers/ability.py:4515 |
| H-ab2 | ability/ma.rs | `メロメロボディ_maybe_infatuate_attacker` | 1 | ✓ |  | handlers/ability.py:4520 |
| H-ab2 | ability/ma.rs | `めんえき_cure_poison_on_enable` | 1 | ✓ |  | handlers/ability.py:4541 |
| H-ab2 | ability/ma.rs | `ものひろい_pickup_foe_item` | 1 | ✓ |  | handlers/ability.py:4549 |
| H-ab2 | ability/ma.rs | `もふもふ_modify_damage` | 1 | ✓ |  | handlers/ability.py:4566 |
| H-ab2 | ability/ma.rs | `もらいび_block_fire` | 1 | ✓ |  | handlers/ability.py:4575 |
| H-ab2 | ability/ta.rs | `たんじゅん_double_stat` | 1 |  |  | handlers/ability.py:2481 |
| H-ab2 | ability/ta.rs | `ダルマモード_revert_form` | 1 |  |  | handlers/ability.py:2533 |
| H-ab2 | ability/ta.rs | `ダルマモード_update_form` | 1 |  |  | handlers/ability.py:2545 |
| H-ab2 | ability/ta.rs | `ダークオーラ_boost_power` | 2 |  |  | handlers/ability.py:2567 |
| H-ab2 | ability/ta.rs | `テラスシェル_overwrite_type_modifier` | 1 |  |  | handlers/ability.py:2685 |
| H-ab2 | ability/ta.rs | `テラスチェンジ_form_change_on_entry` | 1 |  |  | handlers/ability.py:2692 |
| H-ab2 | ability/ta.rs | `てんのめぐみ_boost_secondary_chance` | 1 |  |  | handlers/ability.py:2740 |
| H-ab2 | ability/ta.rs | `デルタストリーム_activate_weather` | 2 |  |  | handlers/ability.py:2745 |
| H-ab2 | ability/ta.rs | `デルタストリーム_deactivate_strong_weather` | 2 |  |  | handlers/ability.py:2749 |
| H-ab2 | ability/ta.rs | `とれないにおい_overwrite_attacker_ability` | 1 |  |  | handlers/ability.py:2865 |
| H-ab2 | ability/ta.rs | `どくくぐつ_confuse_on_poison` | 1 |  |  | handlers/ability.py:2911 |
| H-ab2 | ability/ta.rs | `どくのくさり_maybe_badly_poison` | 1 |  |  | handlers/ability.py:2972 |
| H-ab2 | ability/ha.rs | `はがねつかい_modify_atk` | 1 |  |  | handlers/ability.py:3191 |
| H-ab2 | ability/ha.rs | `はじまりのうみ_activate_weather` | 2 |  |  | handlers/ability.py:3201 |
| H-ab2 | ability/ha.rs | `はじまりのうみ_deactivate_strong_weather` | 2 |  |  | handlers/ability.py:3205 |
| H-ab2 | ability/ha.rs | `ハドロンエンジン_activate_terrain` | 2 |  |  | handlers/ability.py:3234 |
| H-ab2 | ability/ha.rs | `ハドロンエンジン_modify_atk` | 1 |  |  | handlers/ability.py:3238 |
| H-ab2 | ability/ha.rs | `パステルベール_cure_poison_on_enable` | 1 |  |  | handlers/ability.py:3529 |
| H-ab2 | ability/ha.rs | `ひひいろのこどう_activate_weather` | 2 |  |  | handlers/ability.py:3565 |
| H-ab2 | ability/ha.rs | `ひひいろのこどう_modify_atk` | 1 |  |  | handlers/ability.py:3569 |
| H-ab2 | ability/ha.rs | `ヒーリングシフト_modify_priority` | 1 |  |  | handlers/ability.py:3589 |
| H-ab2 | ability/ha.rs | `ふうりょくでんき_on_damage` | 1 |  |  | handlers/ability.py:3681 |
| H-ab2 | ability/ha.rs | `ふうりょくでんき_on_field_activate` | 1 |  |  | handlers/ability.py:3697 |
| H-ab2 | ability/ha.rs | `フェアリーオーラ_boost_power` | 2 |  |  | handlers/ability.py:3712 |
| H-ab2 | ability/ha.rs | `ふくつのたて_boost_B` | 2 |  |  | handlers/ability.py:3774 |
| H-ab2 | ability/ha.rs | `ふしぎなまもり_block_non_effective` | 1 |  |  | handlers/ability.py:3799 |
| H-ab2 | ability/ha.rs | `ふとうのけん_boost_A` | 2 |  |  | handlers/ability.py:3820 |
| H-ab2 | ability/ha.rs | `フラワーギフト_modify_atk` | 1 |  |  | handlers/ability.py:3864 |
| H-ab2 | ability/ha.rs | `フラワーギフト_modify_def` | 1 |  |  | handlers/ability.py:3876 |
| H-ab2 | ability/ha.rs | `ブレインフォース_boost_effective` | 1 |  |  | handlers/ability.py:3937 |
| H-ab2 | ability/ha.rs | `ほろびのボディ_apply_perish_song_on_contact` | 1 |  |  | handlers/ability.py:4088 |
| H-ab2 | ability/ma.rs | `マルチタイプ_apply_type` | 1 |  |  | handlers/ability.py:4292 |
| H-ab2 | ability/ma.rs | `マルチタイプ_block_item_change` | 1 |  |  | handlers/ability.py:4298 |
| H-ab2 | ability/ma.rs | `ミストメイカー_activate_terrain` | 2 |  |  | handlers/ability.py:4344 |
| H-ab2 | ability/ma.rs | `ミラクルスキン_reduce_accuracy` | 1 |  |  | handlers/ability.py:4371 |
| H-it | ailment.rs | `こおり_action` | 1 | ✓ |  | handlers/ailment.py:27 |
| H-it | ailment.rs | `こおり_cure_by_thaw_move` | 1 | ✓ |  | handlers/ailment.py:69 |
| H-it | ailment.rs | `どく_damage` | 1 | ✓ |  | handlers/ailment.py:98 |
| H-it | ailment.rs | `ねむり_check_action` | 1 | ✓ |  | handlers/ailment.py:106 |
| H-it | ailment.rs | `まひ_action` | 1 | ✓ |  | handlers/ailment.py:141 |
| H-it | ailment.rs | `まひ_speed` | 1 | ✓ |  | handlers/ailment.py:159 |
| H-it | ailment.rs | `もうどく_damage` | 1 | ✓ |  | handlers/ailment.py:164 |
| H-it | ailment.rs | `やけど_damage` | 1 | ✓ |  | handlers/ailment.py:178 |
| H-it | ailment.rs | `やけど_modifier` | 1 | ✓ |  | handlers/ailment.py:186 |
| H-it | field.rs | `tick_weather` | 1 | ✓ |  | handlers/field.py:27 |
| H-it | field.rs | `tick_terrain` | 1 | ✓ |  | handlers/field.py:33 |
| H-it | field.rs | `あめ_power_modifier` | 1 | ✓ |  | handlers/field.py:71 |
| H-it | field.rs | `いやしのねがい_heal` | 1 | ✓ |  | handlers/field.py:84 |
| H-it | field.rs | `エレキフィールド_power_modifier` | 1 | ✓ |  | handlers/field.py:101 |
| H-it | field.rs | `エレキフィールド_prevent_nemuke` | 1 | ✓ |  | handlers/field.py:111 |
| H-it | field.rs | `エレキフィールド_prevent_sleep` | 1 | ✓ |  | handlers/field.py:121 |
| H-it | field.rs | `おいかぜ_boost_spe` | 1 | ✓ |  | handlers/field.py:136 |
| H-it | field.rs | `おいかぜ_tick` | 1 | ✓ |  | handlers/field.py:141 |
| H-it | field.rs | `おおあめ_block_fire_move` | 1 | ✓ |  | handlers/field.py:145 |
| H-it | field.rs | `おおひでり_block_water_move` | 1 | ✓ |  | handlers/field.py:156 |
| H-it | field.rs | `オーロラベール_reduce_damage` | 1 | ✓ |  | handlers/field.py:167 |
| H-it | field.rs | `オーロラベール_tick` | 1 | ✓ |  | handlers/field.py:195 |
| H-it | field.rs | `グラスフィールド_boost_move_priority` | 1 | ✓ |  | handlers/field.py:199 |
| H-it | field.rs | `グラスフィールド_heal` | 1 | ✓ |  | handlers/field.py:209 |
| H-it | field.rs | `グラスフィールド_power_modifier` | 1 | ✓ |  | handlers/field.py:216 |
| H-it | field.rs | `サイコフィールド_block_priority_move` | 1 | ✓ |  | handlers/field.py:233 |
| H-it | field.rs | `サイコフィールド_power_modifier` | 1 | ✓ |  | handlers/field.py:252 |
| H-it | field.rs | `しろいきり_prevent_stat_drop` | 1 | ✓ |  | handlers/field.py:262 |
| H-it | field.rs | `しろいきり_tick` | 1 | ✓ |  | handlers/field.py:272 |
| H-it | field.rs | `しんぴのまもり_prevent_ailment` | 1 | ✓ |  | handlers/field.py:276 |
| H-it | field.rs | `しんぴのまもり_prevent_confusion` | 1 | ✓ |  | handlers/field.py:295 |
| H-it | field.rs | `しんぴのまもり_tick` | 1 | ✓ |  | handlers/field.py:310 |
| H-it | field.rs | `じゅうりょく_grounded` | 1 | ✓ |  | handlers/field.py:314 |
| H-it | field.rs | `じゅうりょく_modify_accuracy` | 1 | ✓ |  | handlers/field.py:319 |
| H-it | field.rs | `じゅうりょく_remove_volatiles` | 1 | ✓ |  | handlers/field.py:329 |
| H-it | field.rs | `じゅうりょく_tick` | 1 | ✓ |  | handlers/field.py:337 |
| H-it | field.rs | `ステルスロック_damage` | 1 | ✓ |  | handlers/field.py:341 |
| H-it | field.rs | `すなあらし_boost_spd` | 1 | ✓ |  | handlers/field.py:360 |
| H-it | field.rs | `すなあらし_turn_end` | 1 | ✓ |  | handlers/field.py:371 |
| H-it | field.rs | `トリックルーム_reverse_spe` | 1 | ✓ |  | handlers/field.py:384 |
| H-it | field.rs | `トリックルーム_tick` | 1 | ✓ |  | handlers/field.py:389 |
| H-it | field.rs | `どくびし_apply_poison` | 1 | ✓ |  | handlers/field.py:393 |
| H-it | field.rs | `ねがいごと_heal` | 1 | ✓ |  | handlers/field.py:425 |
| H-it | field.rs | `ねがいごと_tick` | 1 | ✓ |  | handlers/field.py:433 |
| H-it | field.rs | `ねばねばネット_reduce_spe` | 1 | ✓ |  | handlers/field.py:437 |
| H-it | field.rs | `はれ_power_modifier` | 1 | ✓ |  | handlers/field.py:465 |
| H-it | field.rs | `はれ_prevent_freeze` | 1 | ✓ |  | handlers/field.py:478 |
| H-it | field.rs | `ひかりのかべ_reduce_damage` | 1 | ✓ |  | handlers/field.py:485 |
| H-it | field.rs | `ひかりのかべ_tick` | 1 | ✓ |  | handlers/field.py:497 |
| H-it | field.rs | `フェアリーロック_check_trapped` | 1 | ✓ |  | handlers/field.py:501 |
| H-it | field.rs | `フェアリーロック_tick` | 1 | ✓ |  | handlers/field.py:506 |
| H-it | field.rs | `まきびし_damage` | 1 | ✓ |  | handlers/field.py:510 |
| H-it | field.rs | `マジックルーム_apply` | 2 | ✓ |  | handlers/field.py:530 |
| H-it | field.rs | `マジックルーム_remove` | 1 | ✓ |  | handlers/field.py:536 |
| H-it | field.rs | `マジックルーム_tick` | 1 | ✓ |  | handlers/field.py:550 |
| H-it | field.rs | `ミストフィールド_power_modifier` | 1 | ✓ |  | handlers/field.py:573 |
| H-it | field.rs | `ミストフィールド_prevent_ailment` | 1 | ✓ |  | handlers/field.py:583 |
| H-it | field.rs | `ミストフィールド_prevent_confusion` | 1 | ✓ |  | handlers/field.py:603 |
| H-it | field.rs | `みらいよち_damage` | 1 | ✓ |  | handlers/field.py:613 |
| H-it | field.rs | `みらいよち_tick` | 1 | ✓ |  | handlers/field.py:623 |
| H-it | field.rs | `ゆき_boost_def` | 1 | ✓ |  | handlers/field.py:628 |
| H-it | field.rs | `リフレクター_reduce_damage` | 1 | ✓ |  | handlers/field.py:653 |
| H-it | field.rs | `リフレクター_tick` | 1 | ✓ |  | handlers/field.py:669 |
| H-it | field.rs | `ワンダールーム_def_modifier` | 1 | ✓ |  | handlers/field.py:673 |
| H-it | field.rs | `ワンダールーム_tick` | 1 | ✓ |  | handlers/field.py:687 |
| H-it | item/common.rs | `mega_prevent_item_change` | 1 | ✓ |  | handlers/item.py:90 |
| H-it | item/a.rs | `あついいわ_resolve_field_count` | 1 | ✓ |  | handlers/item.py:455 |
| H-it | item/a.rs | `イトケのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:492 |
| H-it | item/a.rs | `いのちのたま_boost_atk` | 1 | ✓ |  | handlers/item.py:496 |
| H-it | item/a.rs | `いのちのたま_recoil` | 1 | ✓ |  | handlers/item.py:503 |
| H-it | item/a.rs | `ウタンのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:580 |
| H-it | item/a.rs | `エレキシード_boost_defense` | 3 | ✓ |  | handlers/item.py:584 |
| H-it | item/common.rs | `flinch_on_hit_10pct` | 1 | ✓ |  | handlers/item.py:599 |
| H-it | item/a.rs | `おおきなねっこ_boost_drain` | 1 | ✓ |  | handlers/item.py:618 |
| H-it | item/a.rs | `オッカのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:623 |
| H-it | item/a.rs | `オボンのみ_heal_on_half_hp` | 1 | ✓ |  | handlers/item.py:627 |
| H-it | item/a.rs | `オレンのみ_heal_on_half_hp` | 1 | ✓ |  | handlers/item.py:631 |
| H-it | item/ka.rs | `かいがらのすず_drain_on_hit` | 1 | ✓ |  | handlers/item.py:672 |
| H-it | item/ka.rs | `かえんだま_apply_burn` | 1 | ✓ |  | handlers/item.py:708 |
| H-it | item/ka.rs | `カゴのみ_cure_sleep` | 3 | ✓ |  | handlers/item.py:713 |
| H-it | item/ka.rs | `カゴのみ_cure_sleep_on_apply` | 1 | ✓ |  | handlers/item.py:717 |
| H-it | item/ka.rs | `カシブのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:722 |
| H-it | item/ka.rs | `かたいいし_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:726 |
| H-it | item/ka.rs | `きあいのタスキ_survive_ohko` | 1 | ✓ |  | handlers/item.py:757 |
| H-it | item/ka.rs | `きあいのハチマキ_survive_by_chance` | 1 | ✓ |  | handlers/item.py:767 |
| H-it | item/ka.rs | `きせきのタネ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:777 |
| H-it | item/ka.rs | `きれいなぬけがら_check_trapped` | 1 | ✓ |  | handlers/item.py:786 |
| H-it | item/ka.rs | `キーのみ_cure_confusion` | 4 | ✓ |  | handlers/item.py:791 |
| H-it | item/ka.rs | `ぎんのこな_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:801 |
| H-it | item/ka.rs | `クラボのみ_cure_paralysis` | 3 | ✓ |  | handlers/item.py:886 |
| H-it | item/ka.rs | `クラボのみ_cure_paralysis_on_apply` | 1 | ✓ |  | handlers/item.py:890 |
| H-it | item/ka.rs | `くろいてっきゅう_halve_speed` | 1 | ✓ |  | handlers/item.py:907 |
| H-it | item/ka.rs | `くろいてっきゅう_negate_floating` | 1 | ✓ |  | handlers/item.py:911 |
| H-it | item/ka.rs | `くろいメガネ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:924 |
| H-it | item/ka.rs | `くろおび_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:928 |
| H-it | item/ka.rs | `グラスシード_boost_defense` | 3 | ✓ |  | handlers/item.py:932 |
| H-it | item/ka.rs | `グランドコート_resolve_field_count` | 1 | ✓ |  | handlers/item.py:936 |
| H-it | item/ka.rs | `こうかくレンズ_modify_accuracy` | 1 | ✓ |  | handlers/item.py:940 |
| H-it | item/ka.rs | `こだわり_lock_move` | 2 | ✓ |  | handlers/item.py:964 |
| H-it | item/ka.rs | `こだわりスカーフ_boost_speed` | 1 | ✓ |  | handlers/item.py:996 |
| H-it | item/ka.rs | `こだわりハチマキ_boost_physical` | 1 | ✓ |  | handlers/item.py:1002 |
| H-it | item/ka.rs | `こだわりメガネ_boost_special` | 1 | ✓ |  | handlers/item.py:1013 |
| H-it | item/ka.rs | `ゴツゴツメット_chip_contact_attacker` | 1 | ✓ |  | handlers/item.py:1033 |
| H-it | item/sa.rs | `サイコシード_boost_spdef` | 3 | ✓ |  | handlers/item.py:1041 |
| H-it | item/sa.rs | `さらさらいわ_resolve_field_count` | 1 | ✓ |  | handlers/item.py:1045 |
| H-it | item/sa.rs | `しめったいわ_resolve_field_count` | 1 | ✓ |  | handlers/item.py:1068 |
| H-it | item/sa.rs | `しめつけバンド_boost_bind_damage` | 1 | ✓ |  | handlers/item.py:1072 |
| H-it | item/sa.rs | `シュカのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1077 |
| H-it | item/sa.rs | `シルクのスカーフ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1086 |
| H-it | item/sa.rs | `しろいハーブ_cancel_stat_drop` | 1 | ✓ |  | handlers/item.py:1090 |
| H-it | item/sa.rs | `しろいハーブ_reset_if_already_lowered` | 2 | ✓ |  | handlers/item.py:1105 |
| H-it | item/sa.rs | `しんぴのしずく_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1131 |
| H-it | item/sa.rs | `じしゃく_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1135 |
| H-it | item/sa.rs | `じゃくてんほけん_boost_on_super_effective` | 1 | ✓ |  | handlers/item.py:1139 |
| H-it | item/sa.rs | `するどいくちばし_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1191 |
| H-it | item/sa.rs | `せんせいのツメ_priority_boost` | 1 | ✓ |  | handlers/item.py:1209 |
| H-it | item/sa.rs | `ソクノのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1224 |
| H-it | item/ta.rs | `たつじんのおび_boost_super_effective` | 1 | ✓ |  | handlers/item.py:1228 |
| H-it | item/ta.rs | `たべのこし_heal` | 1 | ✓ | ✓ | handlers/item.py:1234 |
| H-it | item/ta.rs | `タンガのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1251 |
| H-it | item/ta.rs | `だっしゅつボタン_reserve_switch` | 1 | ✓ |  | handlers/item.py:1342 |
| H-it | item/ta.rs | `ちからのハチマキ_boost_physical` | 1 | ✓ |  | handlers/item.py:1374 |
| H-it | item/ta.rs | `チーゴのみ_cure_burn` | 3 | ✓ |  | handlers/item.py:1381 |
| H-it | item/ta.rs | `チーゴのみ_cure_burn_on_apply` | 1 | ✓ |  | handlers/item.py:1385 |
| H-it | item/ta.rs | `つめたいいわ_resolve_field_count` | 1 | ✓ |  | handlers/item.py:1390 |
| H-it | item/ta.rs | `でんきだま_boost_atk` | 1 | ✓ |  | handlers/item.py:1398 |
| H-it | item/ta.rs | `とけないこおり_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1418 |
| H-it | item/ta.rs | `とつげきチョッキ_boost_spdef` | 1 | ✓ |  | handlers/item.py:1422 |
| H-it | item/ta.rs | `とつげきチョッキ_modify_command_options` | 1 | ✓ |  | handlers/item.py:1429 |
| H-it | item/ta.rs | `どくどくだま_apply_poison` | 1 | ✓ |  | handlers/item.py:1438 |
| H-it | item/ta.rs | `どくバリ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1443 |
| H-it | item/na.rs | `ナナシのみ_cure_freeze` | 3 | ✓ |  | handlers/item.py:1472 |
| H-it | item/na.rs | `ナナシのみ_cure_freeze_on_apply` | 1 | ✓ |  | handlers/item.py:1476 |
| H-it | item/na.rs | `ナモのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1481 |
| H-it | item/na.rs | `のろいのおふだ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1540 |
| H-it | item/na.rs | `ノーマルジュエル_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1544 |
| H-it | item/ha.rs | `ハバンのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1559 |
| H-it | item/ha.rs | `バコウのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1563 |
| H-it | item/ha.rs | `ひかりのこな_reduce_accuracy` | 1 | ✓ |  | handlers/item.py:1633 |
| H-it | item/ha.rs | `ひかりのねんど_resolve_field_count` | 1 | ✓ |  | handlers/item.py:1643 |
| H-it | item/ha.rs | `ヒメリのみ_restore_pp` | 1 | ✓ |  | handlers/item.py:1669 |
| H-it | item/ha.rs | `ヒメリのみ_restore_pp_if_any_move_empty` | 3 | ✓ |  | handlers/item.py:1678 |
| H-it | item/ha.rs | `ビアーのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1696 |
| H-it | item/ha.rs | `ビビリだま_boost_speed_on_intimidate` | 1 | ✓ |  | handlers/item.py:1700 |
| H-it | item/ha.rs | `ピントレンズ_boost_critical_rank` | 1 | ✓ |  | handlers/item.py:1729 |
| H-it | item/ha.rs | `ふうせん_check_floating` | 1 | ✓ |  | handlers/item.py:1745 |
| H-it | item/ha.rs | `ふうせん_pop_on_hit` | 1 | ✓ |  | handlers/item.py:1750 |
| H-it | item/ha.rs | `フォーカスレンズ_boost_accuracy_second` | 1 | ✓ |  | handlers/item.py:1767 |
| H-it | item/ha.rs | `ホズのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:1832 |
| H-it | item/ma.rs | `まがったスプーン_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1864 |
| H-it | item/ma.rs | `ミストシード_boost_spdef` | 3 | ✓ |  | handlers/item.py:1935 |
| H-it | item/ma.rs | `メタルコート_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:1939 |
| H-it | item/ma.rs | `メトロノーム_boost_power` | 1 | ✓ |  | handlers/item.py:1943 |
| H-it | item/ma.rs | `メトロノーム_update_count` | 1 | ✓ |  | handlers/item.py:1951 |
| H-it | item/ma.rs | `メンタルハーブ_cure_mental_volatile` | 1 | ✓ |  | handlers/item.py:1986 |
| H-it | item/ma.rs | `もくたん_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:2000 |
| H-it | item/ma.rs | `ものしりメガネ_boost_special` | 1 | ✓ |  | handlers/item.py:2004 |
| H-it | item/ma.rs | `ものまねハーブ_copy_stat_boost` | 1 | ✓ |  | handlers/item.py:2015 |
| H-it | item/ma.rs | `モモンのみ_cure_poison` | 3 | ✓ |  | handlers/item.py:2034 |
| H-it | item/ma.rs | `モモンのみ_cure_poison_on_apply` | 1 | ✓ |  | handlers/item.py:2038 |
| H-it | item/ya.rs | `ヤチェのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:2052 |
| H-it | item/ya.rs | `やわらかいすな_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:2056 |
| H-it | item/ya.rs | `ようせいのハネ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:2065 |
| H-it | item/ya.rs | `ヨプのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:2069 |
| H-it | item/ya.rs | `ヨロギのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:2073 |
| H-it | item/ra.rs | `ラムのみ_cure_ailment_and_confusion` | 3 | ✓ |  | handlers/item.py:2077 |
| H-it | item/ra.rs | `ラムのみ_cure_ailment_and_confusion_on_apply_ailment` | 1 | ✓ |  | handlers/item.py:2086 |
| H-it | item/ra.rs | `ラムのみ_cure_ailment_and_confusion_on_confuse` | 1 | ✓ |  | handlers/item.py:2095 |
| H-it | item/ra.rs | `りゅうのキバ_modify_power_by_type` | 1 | ✓ |  | handlers/item.py:2106 |
| H-it | item/ra.rs | `リリバのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:2119 |
| H-it | item/ra.rs | `リンドのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:2123 |
| H-it | item/ra.rs | `レッドカード_force_switch` | 1 | ✓ |  | handlers/item.py:2201 |
| H-it | item/ra.rs | `レッドカード_force_switch_on_zero_damage` | 1 | ✓ |  | handlers/item.py:2217 |
| H-it | item/ra.rs | `ロゼルのみ_modify_super_effective_damage` | 1 | ✓ |  | handlers/item.py:2235 |
| H-it | field.rs | `はめつのねがい_damage` | 1 |  |  | handlers/field.py:450 |
| H-it | field.rs | `はめつのねがい_tick` | 1 |  |  | handlers/field.py:460 |
| H-it | field.rs | `みかづきのまい_heal` | 1 |  |  | handlers/field.py:554 |
| H-it | field.rs | `らんきりゅう_type_modifier` | 1 |  |  | handlers/field.py:639 |
| H-it | item/a.rs | `あおぞらプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:437 |
| H-it | item/a.rs | `あかいいと_infatuate_foe` | 1 |  |  | handlers/item.py:441 |
| H-it | item/a.rs | `アッキのみ_boost_defense_on_physical_hit` | 1 |  |  | handlers/item.py:450 |
| H-it | item/a.rs | `あつぞこブーツ_check_hazard_immune` | 1 |  |  | handlers/item.py:459 |
| H-it | item/a.rs | `イアのみ_heal_on_quarter_hp` | 1 |  |  | handlers/item.py:464 |
| H-it | item/a.rs | `いかさまダイス_modify_hit_check_each_time` | 1 |  |  | handlers/item.py:475 |
| H-it | item/a.rs | `いかさまダイス_modify_hit_count` | 1 |  |  | handlers/item.py:480 |
| H-it | item/a.rs | `いかずちプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:488 |
| H-it | item/a.rs | `イバンのみ_boost_priority` | 1 |  |  | handlers/item.py:531 |
| H-it | item/a.rs | `イバンのみ_set_priority_flag` | 1 |  |  | handlers/item.py:550 |
| H-it | item/a.rs | `ウイのみ_heal_on_quarter_hp` | 1 |  |  | handlers/item.py:569 |
| H-it | item/a.rs | `おんみつマント_negate_secondary` | 1 |  |  | handlers/item.py:635 |
| H-it | item/a.rs | `オーガポンのめん_boost_atk` | 1 |  |  | handlers/item.py:657 |
| H-it | item/a.rs | `オーガポンのめん_prevent_item_change` | 1 |  |  | handlers/item.py:664 |
| H-it | item/ka.rs | `カムラのみ_boost_speed` | 1 |  |  | handlers/item.py:730 |
| H-it | item/ka.rs | `からぶりほけん_boost_speed_on_miss` | 1 |  |  | handlers/item.py:735 |
| H-it | item/ka.rs | `がんせきプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:753 |
| H-it | item/ka.rs | `きゅうこん_boost_spatk_on_water_hit` | 1 |  |  | handlers/item.py:781 |
| H-it | item/ka.rs | `くちたけん_form_change` | 2 |  |  | handlers/item.py:805 |
| H-it | item/ka.rs | `くちたけん_prevent_item_change` | 1 |  |  | handlers/item.py:813 |
| H-it | item/ka.rs | `くちたけん_prevent_transfer_to_hero` | 1 |  |  | handlers/item.py:824 |
| H-it | item/ka.rs | `くちたたて_form_change` | 2 |  |  | handlers/item.py:832 |
| H-it | item/ka.rs | `くちたたて_prevent_item_change` | 1 |  |  | handlers/item.py:840 |
| H-it | item/ka.rs | `くちたたて_prevent_transfer_to_hero` | 1 |  |  | handlers/item.py:851 |
| H-it | item/ka.rs | `くっつきバリ_damage_on_turn_end` | 1 |  |  | handlers/item.py:859 |
| H-it | item/ka.rs | `くっつきバリ_transfer_on_contact` | 1 |  |  | handlers/item.py:868 |
| H-it | item/ka.rs | `クリアチャーム_block_stat_drop` | 1 |  |  | handlers/item.py:895 |
| H-it | item/ka.rs | `くろいヘドロ_heal_or_damage` | 1 |  |  | handlers/item.py:915 |
| H-it | item/ka.rs | `こうこうのしっぽ_back_tier` | 1 |  |  | handlers/item.py:950 |
| H-it | item/ka.rs | `こうてつのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:955 |
| H-it | item/ka.rs | `こころのしずく_modify_power` | 1 |  |  | handlers/item.py:959 |
| H-it | item/ka.rs | `こぶしのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1020 |
| H-it | item/ka.rs | `こわもてプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1024 |
| H-it | item/ka.rs | `こんごうだま_modify_power` | 1 |  |  | handlers/item.py:1028 |
| H-it | item/sa.rs | `サンのみ_apply_focus_energy` | 1 |  |  | handlers/item.py:1049 |
| H-it | item/sa.rs | `しずくプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1064 |
| H-it | item/sa.rs | `しらたま_modify_power` | 1 |  |  | handlers/item.py:1081 |
| H-it | item/sa.rs | `しんかのきせき_boost_defenses` | 1 |  |  | handlers/item.py:1118 |
| H-it | item/sa.rs | `ジャポのみ_retaliate_physical` | 1 |  |  | handlers/item.py:1155 |
| H-it | item/sa.rs | `じゅうでんち_boost_atk_on_electric_hit` | 1 |  |  | handlers/item.py:1160 |
| H-it | item/sa.rs | `スターのみ_random_boost` | 1 |  |  | handlers/item.py:1165 |
| H-it | item/sa.rs | `するどいツメ_boost_critical_rank` | 1 |  |  | handlers/item.py:1195 |
| H-it | item/sa.rs | `ズアのみ_boost_spdef` | 1 |  |  | handlers/item.py:1200 |
| H-it | item/sa.rs | `せいれいプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1205 |
| H-it | item/ta.rs | `たまむしのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1242 |
| H-it | item/ta.rs | `タラプのみ_boost_spdef` | 1 |  |  | handlers/item.py:1246 |
| H-it | item/ta.rs | `だいこんごうだま_form_change` | 2 |  |  | handlers/item.py:1255 |
| H-it | item/ta.rs | `だいこんごうだま_modify_power` | 1 |  |  | handlers/item.py:1260 |
| H-it | item/ta.rs | `だいこんごうだま_prevent_item_change` | 1 |  |  | handlers/item.py:1265 |
| H-it | item/ta.rs | `だいこんごうだま_prevent_transfer_to_base_form` | 1 |  |  | handlers/item.py:1273 |
| H-it | item/ta.rs | `だいしらたま_form_change` | 2 |  |  | handlers/item.py:1278 |
| H-it | item/ta.rs | `だいしらたま_modify_power` | 1 |  |  | handlers/item.py:1283 |
| H-it | item/ta.rs | `だいしらたま_prevent_item_change` | 1 |  |  | handlers/item.py:1288 |
| H-it | item/ta.rs | `だいしらたま_prevent_transfer_to_base_form` | 1 |  |  | handlers/item.py:1296 |
| H-it | item/ta.rs | `だいちのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1301 |
| H-it | item/ta.rs | `だいはっきんだま_form_change` | 2 |  |  | handlers/item.py:1305 |
| H-it | item/ta.rs | `だいはっきんだま_modify_power` | 1 |  |  | handlers/item.py:1310 |
| H-it | item/ta.rs | `だいはっきんだま_prevent_item_change` | 1 |  |  | handlers/item.py:1315 |
| H-it | item/ta.rs | `だいはっきんだま_prevent_transfer_to_base_form` | 1 |  |  | handlers/item.py:1323 |
| H-it | item/ta.rs | `だっしゅつパック_reserve_switch` | 1 |  |  | handlers/item.py:1328 |
| H-it | item/ta.rs | `チイラのみ_boost_attack` | 1 |  |  | handlers/item.py:1369 |
| H-it | item/ta.rs | `つららのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1394 |
| H-it | item/ta.rs | `とくせいガード_check_ability_disable` | 1 |  |  | handlers/item.py:1412 |
| H-it | item/na.rs | `ながねぎ_boost_critical_rank` | 1 |  |  | handlers/item.py:1447 |
| H-it | item/na.rs | `ナゾのみ_heal_on_super_effective` | 1 |  |  | handlers/item.py:1454 |
| H-it | item/na.rs | `ねばりのかぎづめ_fix_bind_duration` | 1 |  |  | handlers/item.py:1485 |
| H-it | item/na.rs | `ねらいのまと_negate_immunity` | 1 |  |  | handlers/item.py:1492 |
| H-it | item/na.rs | `のどスプレー_boost_spatk_on_sound` | 1 |  |  | handlers/item.py:1521 |
| H-it | item/ha.rs | `はっきんだま_modify_power` | 1 |  |  | handlers/item.py:1552 |
| H-it | item/ha.rs | `バンジのみ_heal_on_quarter_hp` | 1 |  |  | handlers/item.py:1567 |
| H-it | item/ha.rs | `ばんのうがさ_weather_immune` | 1 |  |  | handlers/item.py:1578 |
| H-it | item/ha.rs | `パワフルハーブ_skip_charge` | 1 |  |  | handlers/item.py:1588 |
| H-it | item/ha.rs | `パンチグローブ_boost_punch_power` | 1 |  |  | handlers/item.py:1614 |
| H-it | item/ha.rs | `パンチグローブ_negate_punch_contact` | 1 |  |  | handlers/item.py:1621 |
| H-it | item/ha.rs | `ひかりごけ_boost_spdef_on_water_hit` | 1 |  |  | handlers/item.py:1628 |
| H-it | item/ha.rs | `ひのたまプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1647 |
| H-it | item/ha.rs | `フィラのみ_heal_on_quarter_hp` | 1 |  |  | handlers/item.py:1734 |
| H-it | item/ha.rs | `ふしぎのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1793 |
| H-it | item/ha.rs | `ブーストエナジー_prevent_item_change` | 1 |  |  | handlers/item.py:1797 |
| H-it | item/ha.rs | `ブーストエナジー_refresh_paradox_charge` | 2 |  |  | handlers/item.py:1827 |
| H-it | item/ha.rs | `ぼうごパット_block_contact_reaction` | 1 |  |  | handlers/item.py:1839 |
| H-it | item/ha.rs | `ぼうじんゴーグル_block_powder_move` | 1 |  |  | handlers/item.py:1849 |
| H-it | item/ha.rs | `ぼうじんゴーグル_block_weather_damage` | 1 |  |  | handlers/item.py:1857 |
| H-it | item/ma.rs | `マゴのみ_heal_on_quarter_hp` | 1 |  |  | handlers/item.py:1868 |
| H-it | item/ma.rs | `ミクルのみ_boost_accuracy` | 1 |  |  | handlers/item.py:1879 |
| H-it | item/ma.rs | `ミクルのみ_clear_flag_after_move` | 1 |  |  | handlers/item.py:1894 |
| H-it | item/ma.rs | `ミクルのみ_set_accuracy_flag` | 1 |  |  | handlers/item.py:1916 |
| H-it | item/ma.rs | `もうどくプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:1996 |
| H-it | item/ma.rs | `もののけプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:2011 |
| H-it | item/ma.rs | `もりのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:2043 |
| H-it | item/ya.rs | `ヤタピのみ_boost_spatk` | 1 |  |  | handlers/item.py:2047 |
| H-it | item/ya.rs | `ゆきだま_boost_attack_on_ice_hit` | 1 |  |  | handlers/item.py:2060 |
| H-it | item/ra.rs | `りゅうのプレート_modify_power_by_type` | 1 |  |  | handlers/item.py:2110 |
| H-it | item/ra.rs | `リュガのみ_boost_defense` | 1 |  |  | handlers/item.py:2114 |
| H-it | item/ra.rs | `ルームサービス_drop_speed_on_switch_in` | 1 |  |  | handlers/item.py:2138 |
| H-it | item/ra.rs | `ルームサービス_drop_speed_on_trick_room` | 1 |  |  | handlers/item.py:2147 |
| H-it | item/ra.rs | `レンブのみ_retaliate_special` | 1 |  |  | handlers/item.py:2230 |
| H-ma1 | move_attack/a.rs | `pivot` | 1 | ✓ |  | handlers/move_attack.py:34 |
| H-ma1 | move_attack/a.rs | `アイアンテール_lower_defender_def` | 1 | ✓ | ✓ | handlers/move_attack.py:67 |
| H-ma1 | move_attack/sa.rs | `_3ぼんのや_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:71 |
| H-ma1 | move_attack/sa.rs | `_3ぼんのや_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:74 |
| H-ma1 | move_attack/a.rs | `アイアンヘッド_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:78 |
| H-ma1 | move_attack/a.rs | `アイアンローラー_check_terrain` | 1 | ✓ |  | handlers/move_attack.py:82 |
| H-ma1 | move_attack/a.rs | `アイアンローラー_clear_terrain` | 1 | ✓ |  | handlers/move_attack.py:93 |
| H-ma1 | move_attack/a.rs | `アイアンローラー_clear_terrain_on_zero_damage` | 1 | ✓ |  | handlers/move_attack.py:99 |
| H-ma1 | move_attack/a.rs | `アイススピナー_clear_terrain` | 1 | ✓ |  | handlers/move_attack.py:112 |
| H-ma1 | move_attack/a.rs | `アイススピナー_clear_terrain_on_zero_damage_hit` | 1 | ✓ |  | handlers/move_attack.py:124 |
| H-ma1 | move_attack/a.rs | `アイスハンマー_lower_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:141 |
| H-ma1 | move_attack/a.rs | `アクアステップ_boost_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:149 |
| H-ma1 | move_attack/a.rs | `アクアブレイク_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:153 |
| H-ma1 | move_attack/a.rs | `あくのはどう_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:157 |
| H-ma1 | move_attack/a.rs | `アクロバット_double_power_when_no_item` | 1 | ✓ |  | handlers/move_attack.py:161 |
| H-ma1 | move_attack/a.rs | `アシストパワー_boost_power_by_rank` | 1 | ✓ |  | handlers/move_attack.py:175 |
| H-ma1 | move_attack/a.rs | `アシッドボム_sharply_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:185 |
| H-ma1 | move_attack/a.rs | `あばれる_apply` | 1 | ✓ |  | handlers/move_attack.py:189 |
| H-ma1 | move_attack/sa.rs | `Gのちから_gravity_boost` | 1 | ✓ |  | handlers/move_attack.py:225 |
| H-ma1 | move_attack/sa.rs | `Gのちから_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:231 |
| H-ma1 | move_attack/a.rs | `アーマーキャノン_lower_attacker_def_spd` | 1 | ✓ |  | handlers/move_attack.py:239 |
| H-ma1 | move_attack/a.rs | `アームハンマー_lower_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:243 |
| H-ma1 | move_attack/a.rs | `いのちがけ_modify_damage` | 1 | ✓ |  | handlers/move_attack.py:289 |
| H-ma1 | move_attack/a.rs | `いびき_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:300 |
| H-ma1 | move_attack/a.rs | `いびき_check_sleep` | 1 | ✓ |  | handlers/move_attack.py:304 |
| H-ma1 | move_attack/a.rs | `いわなだれ_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:319 |
| H-ma1 | move_attack/a.rs | `インファイト_lower_attacker_def_spd` | 1 | ✓ |  | handlers/move_attack.py:324 |
| H-ma1 | move_attack/a.rs | `ウェザーボール_modify_move_type` | 1 | ✓ |  | handlers/move_attack.py:346 |
| H-ma1 | move_attack/a.rs | `ウェザーボール_power_modifier` | 1 | ✓ |  | handlers/move_attack.py:359 |
| H-ma1 | move_attack/a.rs | `ウェーブタックル_recoil` | 1 | ✓ |  | handlers/move_attack.py:370 |
| H-ma1 | move_attack/a.rs | `うたかたのアリア_cure_defender_burn` | 1 | ✓ |  | handlers/move_attack.py:374 |
| H-ma1 | move_attack/a.rs | `うちおとす_apply_grounded` | 1 | ✓ |  | handlers/move_attack.py:389 |
| H-ma1 | move_attack/a.rs | `ウッドハンマー_recoil` | 1 | ✓ |  | handlers/move_attack.py:403 |
| H-ma1 | move_attack/a.rs | `ウッドホーン_drain` | 1 | ✓ |  | handlers/move_attack.py:407 |
| H-ma1 | move_attack/a.rs | `うっぷんばらし_double_power_when_rank_dropped` | 1 | ✓ |  | handlers/move_attack.py:413 |
| H-ma1 | move_attack/a.rs | `うらみつらみ_lower_defender_atk` | 1 | ✓ |  | handlers/move_attack.py:420 |
| H-ma1 | move_attack/a.rs | `エアスラッシュ_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:424 |
| H-ma1 | move_attack/a.rs | `エナジーボール_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:457 |
| H-ma1 | move_attack/a.rs | `エレキネット_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:461 |
| H-ma1 | move_attack/a.rs | `エレキボール_calc_power` | 1 | ✓ |  | handlers/move_attack.py:465 |
| H-ma1 | move_attack/a.rs | `エレクトロビーム_boost_spa` | 1 | ✓ |  | handlers/move_attack.py:493 |
| H-ma1 | move_attack/a.rs | `エレクトロビーム_charge` | 1 | ✓ |  | handlers/move_attack.py:510 |
| H-ma1 | move_attack/a.rs | `エレクトロビーム_weather_skip` | 1 | ✓ |  | handlers/move_attack.py:533 |
| H-ma1 | move_attack/a.rs | `おはかまいり_calc_power` | 1 | ✓ |  | handlers/move_attack.py:559 |
| H-ma1 | move_attack/a.rs | `オーバーヒート_lower_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:572 |
| H-ma1 | move_attack/a.rs | `オーラぐるま_boost_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:580 |
| H-ma1 | move_attack/a.rs | `オーラぐるま_check_move_type` | 1 | ✓ |  | handlers/move_attack.py:584 |
| H-ma1 | move_attack/ka.rs | `カウンター_can_use` | 1 | ✓ |  | handlers/move_attack.py:595 |
| H-ma1 | move_attack/ka.rs | `カウンター_modify_damage` | 1 | ✓ |  | handlers/move_attack.py:609 |
| H-ma1 | move_attack/ka.rs | `かえんほうしゃ_apply_burn_to_defender` | 1 | ✓ | ✓ | handlers/move_attack.py:636 |
| H-ma1 | move_attack/ka.rs | `かえんボール_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:640 |
| H-ma1 | move_attack/ka.rs | `かえんボール_thaw_attacker` | 1 | ✓ |  | handlers/move_attack.py:644 |
| H-ma1 | move_attack/ka.rs | `かかとおとし_apply_confusion` | 1 | ✓ |  | handlers/move_attack.py:658 |
| H-ma1 | move_attack/ka.rs | `かかとおとし_crash` | 1 | ✓ |  | handlers/move_attack.py:672 |
| H-ma1 | move_attack/ka.rs | `かげぬい_apply_no_escape` | 1 | ✓ |  | handlers/move_attack.py:678 |
| H-ma1 | move_attack/ka.rs | `かみくだく_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:697 |
| H-ma1 | move_attack/ka.rs | `かみつく_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:701 |
| H-ma1 | move_attack/ka.rs | `かみなり_accuracy` | 1 | ✓ |  | handlers/move_attack.py:705 |
| H-ma1 | move_attack/sa.rs | `_10まんボルト_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:718 |
| H-ma1 | move_attack/ka.rs | `かみなり_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:722 |
| H-ma1 | move_attack/ka.rs | `かみなりのキバ_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:740 |
| H-ma1 | move_attack/ka.rs | `かみなりのキバ_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:744 |
| H-ma1 | move_attack/ka.rs | `かみなりパンチ_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:748 |
| H-ma1 | move_attack/ka.rs | `からげんき_double_power_when_ailment` | 1 | ✓ |  | handlers/move_attack.py:752 |
| H-ma1 | move_attack/ka.rs | `からげんき_ignore_burn_modifier` | 1 | ✓ |  | handlers/move_attack.py:763 |
| H-ma1 | move_attack/ka.rs | `かわらわり_break_screens` | 1 | ✓ |  | handlers/move_attack.py:778 |
| H-ma1 | move_attack/ka.rs | `がむしゃら_can_use` | 1 | ✓ |  | handlers/move_attack.py:791 |
| H-ma1 | move_attack/ka.rs | `がむしゃら_modify_damage` | 1 | ✓ |  | handlers/move_attack.py:805 |
| H-ma1 | move_attack/ka.rs | `がんせきアックス_set_stealth_rock` | 1 | ✓ |  | handlers/move_attack.py:820 |
| H-ma1 | move_attack/ka.rs | `がんせきふうじ_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:834 |
| H-ma1 | move_attack/ka.rs | `きあいだま_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:838 |
| H-ma1 | move_attack/ka.rs | `きあいパンチ_check_move` | 1 | ✓ |  | handlers/move_attack.py:842 |
| H-ma1 | move_attack/ka.rs | `きあいパンチ_suppress_pp_on_fail` | 1 | ✓ |  | handlers/move_attack.py:856 |
| H-ma1 | move_attack/ka.rs | `きしかいせい_calc_power` | 1 | ✓ |  | handlers/move_attack.py:863 |
| H-ma1 | move_attack/ka.rs | `きまぐレーザー_maybe_double_power` | 1 | ✓ |  | handlers/move_attack.py:872 |
| H-ma1 | move_attack/ka.rs | `きゅうけつ_drain` | 1 | ✓ |  | handlers/move_attack.py:900 |
| H-ma1 | move_attack/ka.rs | `きょけんとつげき_apply_self_volatile` | 1 | ✓ |  | handlers/move_attack.py:906 |
| H-ma1 | move_attack/ka.rs | `キラースピン_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:914 |
| H-ma1 | move_attack/ka.rs | `キラースピン_clear_field` | 1 | ✓ |  | handlers/move_attack.py:918 |
| H-ma1 | move_attack/ka.rs | `ギガドレイン_drain` | 1 | ✓ |  | handlers/move_attack.py:976 |
| H-ma1 | move_attack/ka.rs | `くさむすび_calc_power` | 1 | ✓ |  | handlers/move_attack.py:987 |
| H-ma1 | move_attack/ka.rs | `くさわけ_boost_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:1011 |
| H-ma1 | move_attack/ka.rs | `くちばしキャノン_start_heating` | 1 | ✓ |  | handlers/move_attack.py:1015 |
| H-ma1 | move_attack/ka.rs | `くらいつく_apply_no_escape` | 1 | ✓ |  | handlers/move_attack.py:1027 |
| H-ma1 | move_attack/ka.rs | `クリアスモッグ_reset_defender_rank` | 1 | ✓ |  | handlers/move_attack.py:1047 |
| H-ma1 | move_attack/ka.rs | `クロスポイズン_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1118 |
| H-ma1 | move_attack/ka.rs | `けたぐり_calc_power` | 1 | ✓ |  | handlers/move_attack.py:1138 |
| H-ma1 | move_attack/ka.rs | `ゲップ_check_ate_berry` | 1 | ✓ |  | handlers/move_attack.py:1143 |
| H-ma1 | move_attack/ka.rs | `げんしのちから_boost_all_stats` | 1 | ✓ |  | handlers/move_attack.py:1153 |
| H-ma1 | move_attack/ka.rs | `こうそくスピン_boost_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:1157 |
| H-ma1 | move_attack/ka.rs | `こうそくスピン_clear_field` | 1 | ✓ |  | handlers/move_attack.py:1169 |
| H-ma1 | move_attack/ka.rs | `こおりのキバ_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:1188 |
| H-ma1 | move_attack/ka.rs | `こおりのキバ_apply_freeze` | 1 | ✓ |  | handlers/move_attack.py:1192 |
| H-ma1 | move_attack/ka.rs | `こごえるかぜ_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:1210 |
| H-ma1 | move_attack/ka.rs | `コメットパンチ_boost_attacker_atk` | 1 | ✓ |  | handlers/move_attack.py:1222 |
| H-ma1 | move_attack/ka.rs | `ゴッドバード_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:1249 |
| H-ma1 | move_attack/ka.rs | `ゴールドラッシュ_sharply_lower_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:1253 |
| H-ma1 | move_attack/sa.rs | `サイコキネシス_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:1262 |
| H-ma1 | move_attack/sa.rs | `サイコノイズ_apply_volatile_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1266 |
| H-ma1 | move_attack/sa.rs | `サイコファング_break_screens` | 1 | ✓ |  | handlers/move_attack.py:1271 |
| H-ma1 | move_attack/sa.rs | `さわぐ_apply` | 1 | ✓ |  | handlers/move_attack.py:1311 |
| H-ma1 | move_attack/sa.rs | `サンダーダイブ_crash` | 1 | ✓ |  | handlers/move_attack.py:1327 |
| H-ma1 | move_attack/sa.rs | `シェルアームズ_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1337 |
| H-ma1 | move_attack/sa.rs | `シェルアームズ_check_contact` | 1 | ✓ |  | handlers/move_attack.py:1341 |
| H-ma1 | move_attack/sa.rs | `シェルアームズ_modify_move_category` | 1 | ✓ |  | handlers/move_attack.py:1346 |
| H-ma1 | move_attack/sa.rs | `シェルブレード_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:1367 |
| H-ma1 | move_attack/sa.rs | `しおづけ_apply_volatile_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1371 |
| H-ma1 | move_attack/sa.rs | `しおふき_calc_power` | 1 | ✓ |  | handlers/move_attack.py:1376 |
| H-ma1 | move_attack/sa.rs | `しっとのほのお_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1393 |
| H-ma1 | move_attack/sa.rs | `しっぺがえし_double_power_when_second` | 1 | ✓ |  | handlers/move_attack.py:1400 |
| H-ma1 | move_attack/sa.rs | `しねんのずつき_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:1417 |
| H-ma1 | move_attack/sa.rs | `シャカシャカほう_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1421 |
| H-ma1 | move_attack/sa.rs | `シャカシャカほう_drain` | 1 | ✓ |  | handlers/move_attack.py:1425 |
| H-ma1 | move_attack/sa.rs | `シャカシャカほう_thaw_attacker` | 1 | ✓ |  | handlers/move_attack.py:1431 |
| H-ma1 | move_attack/sa.rs | `シャドーボール_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:1445 |
| H-ma1 | move_attack/sa.rs | `じごくづき_apply_volatile_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1475 |
| H-ma1 | move_attack/sa.rs | `じたばた_calc_power` | 1 | ✓ |  | handlers/move_attack.py:1480 |
| H-ma1 | move_attack/sa.rs | `じだんだ_calc_power` | 1 | ✓ |  | handlers/move_attack.py:1485 |
| H-ma1 | move_attack/sa.rs | `じならし_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:1494 |
| H-ma1 | move_attack/sa.rs | `じばく_pay_hp` | 1 | ✓ |  | handlers/move_attack.py:1498 |
| H-ma1 | move_attack/sa.rs | `ジャイロボール_calc_power` | 1 | ✓ |  | handlers/move_attack.py:1504 |
| H-ma1 | move_attack/sa.rs | `じゃれつく_lower_defender_atk` | 1 | ✓ |  | handlers/move_attack.py:1524 |
| H-ma1 | move_attack/sa.rs | `じんつうりき_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:1528 |
| H-ma1 | move_attack/sa.rs | `スケイルショット_apply_stat_change` | 1 | ✓ |  | handlers/move_attack.py:1554 |
| H-ma1 | move_attack/sa.rs | `スケイルノイズ_lower_attacker_def` | 1 | ✓ |  | handlers/move_attack.py:1567 |
| H-ma1 | move_attack/sa.rs | `すてみタックル_recoil` | 1 | ✓ |  | handlers/move_attack.py:1590 |
| H-ma1 | move_attack/ta.rs | `DDラリアット_ignore_def_rank` | 1 | ✓ |  | handlers/move_attack.py:1606 |
| H-ma1 | move_attack/sa.rs | `せいなるつるぎ_ignore_def_rank` | 1 | ✓ |  | handlers/move_attack.py:1611 |
| H-ma1 | move_attack/sa.rs | `せいなるつるぎ_ignore_evasion` | 1 | ✓ |  | handlers/move_attack.py:1616 |
| H-ma1 | move_attack/sa.rs | `ぜったいれいど_check_ice_immunity` | 1 | ✓ |  | handlers/move_attack.py:1640 |
| H-ma1 | move_attack/sa.rs | `ぜったいれいど_modify_accuracy` | 1 | ✓ |  | handlers/move_attack.py:1655 |
| H-ma1 | move_attack/sa.rs | `ソウルクラッシュ_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:1662 |
| H-ma1 | move_attack/sa.rs | `ソーラービーム_charge` | 1 | ✓ |  | handlers/move_attack.py:1666 |
| H-ma1 | move_attack/sa.rs | `ソーラービーム_halve_power` | 1 | ✓ |  | handlers/move_attack.py:1671 |
| H-ma1 | move_attack/sa.rs | `ソーラービーム_weather_skip` | 1 | ✓ |  | handlers/move_attack.py:1684 |
| H-ma1 | move_attack/sa.rs | `ソーラーブレード_charge` | 1 | ✓ |  | handlers/move_attack.py:1731 |
| H-ma1 | move_attack/sa.rs | `ソーラーブレード_weather_skip` | 1 | ✓ |  | handlers/move_attack.py:1736 |
| H-ma1 | move_attack/ta.rs | `たきのぼり_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:1741 |
| H-ma1 | move_attack/ta.rs | `たたりめ_double_power_when_ailment` | 1 | ✓ |  | handlers/move_attack.py:1745 |
| H-ma1 | move_attack/ta.rs | `だいちのちから_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:1756 |
| H-ma1 | move_attack/ta.rs | `だいちのはどう_modify_move_type` | 1 | ✓ |  | handlers/move_attack.py:1760 |
| H-ma1 | move_attack/ta.rs | `だいちのはどう_power_modifier` | 1 | ✓ |  | handlers/move_attack.py:1777 |
| H-ma1 | move_attack/ta.rs | `だいばくはつ_pay_hp` | 1 | ✓ |  | handlers/move_attack.py:1787 |
| H-ma1 | move_attack/ta.rs | `だいもんじ_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1793 |
| H-ma1 | move_attack/ta.rs | `だくりゅう_lower_defender_accuracy` | 1 | ✓ |  | handlers/move_attack.py:1801 |
| H-ma1 | move_attack/ta.rs | `ダストシュート_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1805 |
| H-ma1 | move_attack/ta.rs | `ダメおし_double_power_when_hit` | 1 | ✓ |  | handlers/move_attack.py:1809 |
| H-ma1 | move_attack/ta.rs | `チャージビーム_boost_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:1818 |
| H-ma1 | move_attack/ta.rs | `つけあがる_calc_power` | 1 | ✓ |  | handlers/move_attack.py:1822 |
| H-ma1 | move_attack/ta.rs | `つららおとし_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:1847 |
| H-ma1 | move_attack/ta.rs | `てっていこうせん_pay_hp` | 1 | ✓ |  | handlers/move_attack.py:1851 |
| H-ma1 | move_attack/ta.rs | `であいがしら_check_first_turn` | 1 | ✓ |  | handlers/move_attack.py:1928 |
| H-ma1 | move_attack/ta.rs | `デカハンマー_apply_reuse_block` | 1 | ✓ |  | handlers/move_attack.py:1942 |
| H-ma1 | move_attack/ta.rs | `でんこうそうげき_fail_if_no_electric_type` | 1 | ✓ |  | handlers/move_attack.py:1962 |
| H-ma1 | move_attack/ta.rs | `でんこうそうげき_remove_electric_type` | 1 | ✓ |  | handlers/move_attack.py:1973 |
| H-ma1 | move_attack/ta.rs | `でんじほう_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:1984 |
| H-ma1 | move_attack/ta.rs | `とっておき_check_used_all_moves` | 1 | ✓ |  | handlers/move_attack.py:1992 |
| H-ma1 | move_attack/ta.rs | `とどめばり_boost_attacker_atk` | 1 | ✓ |  | handlers/move_attack.py:2009 |
| H-ma1 | move_attack/ta.rs | `とびかかる_lower_defender_atk` | 1 | ✓ |  | handlers/move_attack.py:2018 |
| H-ma1 | move_attack/ta.rs | `とびつく_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:2032 |
| H-ma1 | move_attack/ta.rs | `とびはねる_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2036 |
| H-ma1 | move_attack/ta.rs | `とびひざげり_crash` | 1 | ✓ |  | handlers/move_attack.py:2040 |
| H-ma1 | move_attack/ta.rs | `ともえなげ_force_switch` | 1 | ✓ |  | handlers/move_attack.py:2075 |
| H-ma1 | move_attack/ta.rs | `トライアタック_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2080 |
| H-ma1 | move_attack/ta.rs | `トロピカルキック_lower_defender_atk` | 1 | ✓ |  | handlers/move_attack.py:2100 |
| H-ma1 | move_attack/ta.rs | `どくづき_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2104 |
| H-ma1 | move_attack/ta.rs | `どくどくのキバ_apply_toxic_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2108 |
| H-ma1 | move_attack/ta.rs | `どくばりセンボン_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2116 |
| H-ma1 | move_attack/ta.rs | `どくばりセンボン_double_power_when_poisoned` | 1 | ✓ |  | handlers/move_attack.py:2120 |
| H-ma1 | move_attack/ta.rs | `ドラゴンエナジー_calc_power` | 1 | ✓ |  | handlers/move_attack.py:2127 |
| H-ma1 | move_attack/ta.rs | `ドラゴンダイブ_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:2133 |
| H-ma1 | move_attack/ta.rs | `ドラゴンテール_force_switch` | 1 | ✓ |  | handlers/move_attack.py:2137 |
| H-ma1 | move_attack/ta.rs | `ドラムアタック_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:2142 |
| H-ma1 | move_attack/ta.rs | `ドレインキッス_drain` | 1 | ✓ |  | handlers/move_attack.py:2146 |
| H-ma1 | move_attack/ta.rs | `ドレインパンチ_drain` | 1 | ✓ |  | handlers/move_attack.py:2152 |
| H-ma1 | move_attack/ta.rs | `どろかけ_lower_defender_accuracy` | 1 | ✓ |  | handlers/move_attack.py:2158 |
| H-ma1 | move_attack/ta.rs | `どろぼう_steal_item` | 1 | ✓ |  | handlers/move_attack.py:2166 |
| H-ma1 | move_attack/a.rs | `apply_bind_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2709 |
| H-ma1 | move_attack/a.rs | `あおいほのお_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:145 |
| H-ma1 | move_attack/a.rs | `アフロブレイク_recoil` | 1 |  |  | handlers/move_attack.py:217 |
| H-ma1 | move_attack/a.rs | `あやしいかぜ_boost_all_stats` | 1 |  |  | handlers/move_attack.py:221 |
| H-ma1 | move_attack/a.rs | `あわ_lower_defender_spe` | 1 |  |  | handlers/move_attack.py:235 |
| H-ma1 | move_attack/a.rs | `いじげんホール_remove_protect` | 1 |  |  | handlers/move_attack.py:247 |
| H-ma1 | move_attack/a.rs | `いじげんラッシュ_lower_attacker_def` | 1 |  |  | handlers/move_attack.py:261 |
| H-ma1 | move_attack/a.rs | `いじげんラッシュ_remove_protect` | 1 |  |  | handlers/move_attack.py:265 |
| H-ma1 | move_attack/a.rs | `いてつくしせん_apply_freeze_to_defender` | 1 |  |  | handlers/move_attack.py:279 |
| H-ma1 | move_attack/a.rs | `いにしえのうた_apply_sleep_to_defender` | 1 |  |  | handlers/move_attack.py:284 |
| H-ma1 | move_attack/a.rs | `いわくだき_lower_defender_def` | 1 |  |  | handlers/move_attack.py:315 |
| H-ma1 | move_attack/a.rs | `エコーボイス_calc_power` | 1 |  |  | handlers/move_attack.py:437 |
| H-ma1 | move_attack/a.rs | `エコーボイス_record_use` | 1 |  |  | handlers/move_attack.py:446 |
| H-ma1 | move_attack/a.rs | `おしゃべり_apply_confusion` | 1 |  |  | handlers/move_attack.py:550 |
| H-ma1 | move_attack/a.rs | `おどろかす_apply_flinch` | 1 |  |  | handlers/move_attack.py:555 |
| H-ma1 | move_attack/a.rs | `オーラウイング_boost_attacker_spe` | 1 |  |  | handlers/move_attack.py:576 |
| H-ma1 | move_attack/a.rs | `オーロラビーム_lower_defender_atk` | 1 |  |  | handlers/move_attack.py:591 |
| H-ma1 | move_attack/ka.rs | `かえんぐるま_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:614 |
| H-ma1 | move_attack/ka.rs | `かえんぐるま_thaw_attacker` | 1 |  |  | handlers/move_attack.py:618 |
| H-ma1 | move_attack/ka.rs | `かえんだん_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:632 |
| H-ma1 | move_attack/ka.rs | `かたきうち_calc_power` | 1 |  |  | handlers/move_attack.py:688 |
| H-ma1 | move_attack/ka.rs | `かみなりあらし_accuracy` | 1 |  |  | handlers/move_attack.py:726 |
| H-ma1 | move_attack/ka.rs | `かみなりあらし_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:736 |
| H-ma1 | move_attack/ka.rs | `からみつく_lower_defender_spe` | 1 |  |  | handlers/move_attack.py:774 |
| H-ma1 | move_attack/ka.rs | `ガリョウテンセイ_lower_attacker_def_spd` | 1 |  |  | handlers/move_attack.py:811 |
| H-ma1 | move_attack/ka.rs | `ぎんいろのかぜ_boost_all_stats` | 1 |  |  | handlers/move_attack.py:983 |
| H-ma1 | move_attack/ka.rs | `クロスサンダー_calc_power` | 1 |  |  | handlers/move_attack.py:1070 |
| H-ma1 | move_attack/ka.rs | `クロスサンダー_record_hit` | 1 |  |  | handlers/move_attack.py:1082 |
| H-ma1 | move_attack/ka.rs | `クロスフレイム_calc_power` | 1 |  |  | handlers/move_attack.py:1088 |
| H-ma1 | move_attack/ka.rs | `クロスフレイム_record_hit` | 1 |  |  | handlers/move_attack.py:1098 |
| H-ma1 | move_attack/ka.rs | `クロスフレイム_thaw_attacker` | 1 |  |  | handlers/move_attack.py:1104 |
| H-ma1 | move_attack/ka.rs | `クロロブラスト_recoil` | 1 |  |  | handlers/move_attack.py:1122 |
| H-ma1 | move_attack/ka.rs | `グロウパンチ_boost_attacker_atk` | 1 |  |  | handlers/move_attack.py:1134 |
| H-ma1 | move_attack/a.rs | `効果抜群時威力ブースト` | 1 |  |  | handlers/move_attack.py:1175 |
| H-ma1 | move_attack/ka.rs | `こがらしあらし_accuracy` | 1 |  |  | handlers/move_attack.py:1196 |
| H-ma1 | move_attack/ka.rs | `こがらしあらし_lower_defender_spe` | 1 |  |  | handlers/move_attack.py:1206 |
| H-ma1 | move_attack/ka.rs | `こごえるせかい_lower_defender_spe` | 1 |  |  | handlers/move_attack.py:1214 |
| H-ma1 | move_attack/ka.rs | `こなゆき_apply_freeze_to_defender` | 1 |  |  | handlers/move_attack.py:1218 |
| H-ma1 | move_attack/ka.rs | `ころがる_apply` | 1 |  |  | handlers/move_attack.py:1226 |
| H-ma1 | move_attack/ka.rs | `コールドフレア_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:1245 |
| H-ma1 | move_attack/sa.rs | `サイケこうせん_apply_confusion_to_defender` | 1 |  |  | handlers/move_attack.py:1257 |
| H-ma1 | move_attack/sa.rs | `サイコブレイド_calc_power` | 1 |  |  | handlers/move_attack.py:1284 |
| H-ma1 | move_attack/sa.rs | `サイコブースト_sharply_lower_attacker_spa` | 1 |  |  | handlers/move_attack.py:1294 |
| H-ma1 | move_attack/sa.rs | `さばきのつぶて_modify_move_type` | 1 |  |  | handlers/move_attack.py:1298 |
| H-ma1 | move_attack/sa.rs | `しおみず_double_power_if_defender_hp_half_or_less` | 1 |  |  | handlers/move_attack.py:1382 |
| H-ma1 | move_attack/sa.rs | `したでなめる_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:1389 |
| H-ma1 | move_attack/sa.rs | `シャドーレイ_disable_defender_ability` | 1 |  |  | handlers/move_attack.py:1449 |
| H-ma1 | move_attack/sa.rs | `シャドーレイ_restore_defender_ability` | 1 |  |  | handlers/move_attack.py:1457 |
| H-ma1 | move_attack/sa.rs | `しんぴのちから_boost_attacker_spa` | 1 |  |  | handlers/move_attack.py:1463 |
| H-ma1 | move_attack/sa.rs | `シードフレア_sharply_lower_defender_spd` | 1 |  |  | handlers/move_attack.py:1467 |
| H-ma1 | move_attack/sa.rs | `じごくぐるま_recoil` | 1 |  |  | handlers/move_attack.py:1471 |
| H-ma1 | move_attack/sa.rs | `じゃどくのくさり_apply_toxic_to_defender` | 1 |  |  | handlers/move_attack.py:1520 |
| H-ma1 | move_attack/sa.rs | `じんらい_try_move` | 1 |  |  | handlers/move_attack.py:1532 |
| H-ma1 | move_attack/sa.rs | `すいとる_drain` | 1 |  |  | handlers/move_attack.py:1548 |
| H-ma1 | move_attack/sa.rs | `スチームバースト_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:1572 |
| H-ma1 | move_attack/sa.rs | `スチームバースト_thaw_attacker` | 1 |  |  | handlers/move_attack.py:1576 |
| H-ma1 | move_attack/sa.rs | `スパーク_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:1594 |
| H-ma1 | move_attack/sa.rs | `スモッグ_apply_poison_to_defender` | 1 |  |  | handlers/move_attack.py:1598 |
| H-ma1 | move_attack/sa.rs | `ずつき_apply_flinch` | 1 |  |  | handlers/move_attack.py:1602 |
| H-ma1 | move_attack/sa.rs | `せいなるほのお_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:1622 |
| H-ma1 | move_attack/sa.rs | `せいなるほのお_thaw_attacker` | 1 |  |  | handlers/move_attack.py:1626 |
| H-ma1 | move_attack/ta.rs | `たつまき_apply_flinch` | 1 |  |  | handlers/move_attack.py:1752 |
| H-ma1 | move_attack/ta.rs | `ダイヤストーム_sharply_boost_attacker_def` | 1 |  |  | handlers/move_attack.py:1797 |
| H-ma1 | move_attack/ta.rs | `ツタこんぼう_modify_move_type` | 1 |  |  | handlers/move_attack.py:1834 |
| H-ma1 | move_attack/ta.rs | `テラクラスター_modify_move_category` | 1 |  |  | handlers/move_attack.py:1861 |
| H-ma1 | move_attack/ta.rs | `テラクラスター_modify_move_type` | 1 |  |  | handlers/move_attack.py:1872 |
| H-ma1 | move_attack/ta.rs | `テラクラスター_reduce_damage` | 1 |  |  | handlers/move_attack.py:1879 |
| H-ma1 | move_attack/ta.rs | `テラバースト_modify_move_category` | 1 |  |  | handlers/move_attack.py:1889 |
| H-ma1 | move_attack/ta.rs | `テラバースト_modify_move_type` | 1 |  |  | handlers/move_attack.py:1899 |
| H-ma1 | move_attack/ta.rs | `テラバースト_stellar_power` | 1 |  |  | handlers/move_attack.py:1907 |
| H-ma1 | move_attack/ta.rs | `テラバースト_stellar_stat_drop` | 1 |  |  | handlers/move_attack.py:1920 |
| H-ma1 | move_attack/ta.rs | `デスウイング_drain` | 1 |  |  | handlers/move_attack.py:1952 |
| H-ma1 | move_attack/ta.rs | `でんきショック_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:1958 |
| H-ma1 | move_attack/ta.rs | `とっしん_recoil` | 1 |  |  | handlers/move_attack.py:1988 |
| H-ma1 | move_attack/ta.rs | `とびげり_crash` | 1 |  |  | handlers/move_attack.py:2022 |
| H-ma1 | move_attack/ta.rs | `どくばり_apply_poison_to_defender` | 1 |  |  | handlers/move_attack.py:2112 |
| H-ma1 | move_attack/ta.rs | `どろばくだん_lower_defender_accuracy` | 1 |  |  | handlers/move_attack.py:2162 |
| H-ma2 | move_attack/na.rs | `ナイトバースト_lower_defender_accuracy` | 1 | ✓ |  | handlers/move_attack.py:2172 |
| H-ma2 | move_attack/na.rs | `なげつける_apply_item_effect` | 1 | ✓ |  | handlers/move_attack.py:2187 |
| H-ma2 | move_attack/na.rs | `なげつける_calc_power` | 1 | ✓ |  | handlers/move_attack.py:2426 |
| H-ma2 | move_attack/na.rs | `なげつける_check_item` | 1 | ✓ |  | handlers/move_attack.py:2440 |
| H-ma2 | move_attack/na.rs | `なげつける_consume_item` | 2 | ✓ |  | handlers/move_attack.py:2468 |
| H-ma2 | move_attack/na.rs | `にぎりつぶす_calc_power` | 1 | ✓ |  | handlers/move_attack.py:2502 |
| H-ma2 | move_attack/na.rs | `ニトロチャージ_boost_attacker_spe` | 1 | ✓ |  | handlers/move_attack.py:2512 |
| H-ma2 | move_attack/na.rs | `ねこだまし_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:2516 |
| H-ma2 | move_attack/na.rs | `ねこだまし_check_first_turn` | 1 | ✓ |  | handlers/move_attack.py:2520 |
| H-ma2 | move_attack/na.rs | `ねっさのだいち_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2548 |
| H-ma2 | move_attack/na.rs | `ねっさのだいち_thaw_attacker` | 1 | ✓ |  | handlers/move_attack.py:2552 |
| H-ma2 | move_attack/na.rs | `ねっとう_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2566 |
| H-ma2 | move_attack/na.rs | `ねっとう_thaw_attacker` | 1 | ✓ |  | handlers/move_attack.py:2570 |
| H-ma2 | move_attack/na.rs | `ねっぷう_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2584 |
| H-ma2 | move_attack/na.rs | `のしかかり_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2593 |
| H-ma2 | move_attack/ha.rs | `はいよるいちげき_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:2636 |
| H-ma2 | move_attack/ha.rs | `はがねのつばさ_boost_attacker_def` | 1 | ✓ |  | handlers/move_attack.py:2640 |
| H-ma2 | move_attack/ha.rs | `はきだす_apply_after` | 1 | ✓ |  | handlers/move_attack.py:2644 |
| H-ma2 | move_attack/ha.rs | `はきだす_calc_power` | 1 | ✓ |  | handlers/move_attack.py:2668 |
| H-ma2 | move_attack/ha.rs | `はきだす_check_can_use` | 1 | ✓ |  | handlers/move_attack.py:2675 |
| H-ma2 | move_attack/ha.rs | `はたきおとす_power` | 1 | ✓ |  | handlers/move_attack.py:2690 |
| H-ma2 | move_attack/ha.rs | `はたきおとす_remove_item` | 1 | ✓ |  | handlers/move_attack.py:2723 |
| H-ma2 | move_attack/ha.rs | `はめつのひかり_recoil` | 1 | ✓ |  | handlers/move_attack.py:2785 |
| H-ma2 | move_attack/ha.rs | `はやてがえし_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:2789 |
| H-ma2 | move_attack/ha.rs | `はやてがえし_try_move` | 1 | ✓ |  | handlers/move_attack.py:2821 |
| H-ma2 | move_attack/ha.rs | `ハードプレス_calc_power` | 1 | ✓ |  | handlers/move_attack.py:2839 |
| H-ma2 | move_attack/ha.rs | `ばかぢから_lower_attacker_atk_def` | 1 | ✓ |  | handlers/move_attack.py:2848 |
| H-ma2 | move_attack/ha.rs | `ばくれつパンチ_apply_confusion_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2852 |
| H-ma2 | move_attack/ha.rs | `バリアーラッシュ_boost_attacker_def` | 1 | ✓ |  | handlers/move_attack.py:2861 |
| H-ma2 | move_attack/ha.rs | `バークアウト_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:2866 |
| H-ma2 | move_attack/ha.rs | `パラボラチャージ_drain` | 1 | ✓ |  | handlers/move_attack.py:2874 |
| H-ma2 | move_attack/ha.rs | `ひけんちえなみ_set_spikes` | 1 | ✓ |  | handlers/move_attack.py:2880 |
| H-ma2 | move_attack/ha.rs | `ひゃっきやこう_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2922 |
| H-ma2 | move_attack/ha.rs | `ひゃっきやこう_double_power_when_ailment` | 1 | ✓ |  | handlers/move_attack.py:2926 |
| H-ma2 | move_attack/ha.rs | `ひやみず_lower_defender_atk` | 1 | ✓ |  | handlers/move_attack.py:2933 |
| H-ma2 | move_attack/ha.rs | `ひょうざんおろし_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:2937 |
| H-ma2 | move_attack/ha.rs | `ヒートスタンプ_calc_power` | 1 | ✓ |  | handlers/move_attack.py:2941 |
| H-ma2 | move_attack/ha.rs | `びりびりちくちく_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:2946 |
| H-ma2 | move_attack/ha.rs | `ふいうち_try_move` | 1 | ✓ |  | handlers/move_attack.py:2972 |
| H-ma2 | move_attack/ha.rs | `フェイタルクロー_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_attack.py:2987 |
| H-ma2 | move_attack/ha.rs | `フェイント_remove_protect` | 1 | ✓ |  | handlers/move_attack.py:3013 |
| H-ma2 | move_attack/ha.rs | `ふくろだたき_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3049 |
| H-ma2 | move_attack/ha.rs | `ふくろだたき_hit_count` | 1 | ✓ |  | handlers/move_attack.py:3073 |
| H-ma2 | move_attack/ha.rs | `ふぶき_accuracy` | 1 | ✓ |  | handlers/move_attack.py:3081 |
| H-ma2 | move_attack/ha.rs | `ふぶき_apply_freeze_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3091 |
| H-ma2 | move_attack/ha.rs | `フライングプレス_add_flying_type` | 1 | ✓ |  | handlers/move_attack.py:3099 |
| H-ma2 | move_attack/ha.rs | `フリーズドライ_water_effectiveness` | 1 | ✓ |  | handlers/move_attack.py:3112 |
| H-ma2 | move_attack/ha.rs | `フレアソング_boost_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:3129 |
| H-ma2 | move_attack/ha.rs | `フレアドライブ_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3133 |
| H-ma2 | move_attack/ha.rs | `フレアドライブ_recoil` | 1 | ✓ |  | handlers/move_attack.py:3137 |
| H-ma2 | move_attack/ha.rs | `フレアドライブ_thaw_attacker` | 1 | ✓ |  | handlers/move_attack.py:3141 |
| H-ma2 | move_attack/ha.rs | `ふんえん_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3155 |
| H-ma2 | move_attack/ha.rs | `ふんか_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3159 |
| H-ma2 | move_attack/ha.rs | `ふんどのこぶし_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3165 |
| H-ma2 | move_attack/ha.rs | `ぶきみなじゅもん_reduce_defender_pp` | 1 | ✓ |  | handlers/move_attack.py:3177 |
| H-ma2 | move_attack/ha.rs | `ぶちかまし_lower_attacker_def_spd` | 1 | ✓ |  | handlers/move_attack.py:3207 |
| H-ma2 | move_attack/ha.rs | `ブレイククロー_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:3221 |
| H-ma2 | move_attack/ha.rs | `ブレイズキック_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3225 |
| H-ma2 | move_attack/ha.rs | `ブレイブバード_recoil` | 1 | ✓ |  | handlers/move_attack.py:3229 |
| H-ma2 | move_attack/ha.rs | `ヘドロウェーブ_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3273 |
| H-ma2 | move_attack/ha.rs | `ヘドロばくだん_apply_poison_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3281 |
| H-ma2 | move_attack/ha.rs | `ヘビーボンバー_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3285 |
| H-ma2 | move_attack/ha.rs | `ベノムショック_double_power_when_poisoned` | 1 | ✓ |  | handlers/move_attack.py:3290 |
| H-ma2 | move_attack/ha.rs | `ほうでん_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3301 |
| H-ma2 | move_attack/ha.rs | `ほうふく_check_can_use` | 1 | ✓ |  | handlers/move_attack.py:3305 |
| H-ma2 | move_attack/ha.rs | `ほうふく_modify_damage` | 1 | ✓ |  | handlers/move_attack.py:3319 |
| H-ma2 | move_attack/ha.rs | `ほっぺすりすり_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3324 |
| H-ma2 | move_attack/ha.rs | `ほのおのキバ_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3328 |
| H-ma2 | move_attack/ha.rs | `ほのおのキバ_apply_flinch` | 1 | ✓ |  | handlers/move_attack.py:3332 |
| H-ma2 | move_attack/ha.rs | `ほのおのパンチ_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3336 |
| H-ma2 | move_attack/ha.rs | `ほのおのまい_boost_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:3340 |
| H-ma2 | move_attack/ha.rs | `ほのおのムチ_lower_defender_def` | 1 | ✓ |  | handlers/move_attack.py:3344 |
| H-ma2 | move_attack/ha.rs | `ぼうふう_accuracy` | 1 | ✓ |  | handlers/move_attack.py:3348 |
| H-ma2 | move_attack/ha.rs | `ぼうふう_apply_confusion_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3360 |
| H-ma2 | move_attack/ha.rs | `ボルテッカー_apply_paralysis_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3365 |
| H-ma2 | move_attack/ha.rs | `ボルテッカー_recoil` | 1 | ✓ |  | handlers/move_attack.py:3369 |
| H-ma2 | move_attack/ha.rs | `ポルターガイスト_check_item` | 1 | ✓ |  | handlers/move_attack.py:3381 |
| H-ma2 | move_attack/ma.rs | `マジカルフレイム_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:3397 |
| H-ma2 | move_attack/ma.rs | `マッドショット_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:3402 |
| H-ma2 | move_attack/ma.rs | `ミストバースト_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3406 |
| H-ma2 | move_attack/ma.rs | `ミストバースト_pay_hp` | 1 | ✓ |  | handlers/move_attack.py:3420 |
| H-ma2 | move_attack/ma.rs | `ミストボール_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:3426 |
| H-ma2 | move_attack/ma.rs | `みずあめボム_apply_volatile_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3430 |
| H-ma2 | move_attack/ma.rs | `みずのはどう_apply_confusion_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3435 |
| H-ma2 | move_attack/ma.rs | `みらいよち_charge` | 1 | ✓ |  | handlers/move_attack.py:3452 |
| H-ma2 | move_attack/ma.rs | `みらいよち_fail_check` | 1 | ✓ |  | handlers/move_attack.py:3485 |
| H-ma2 | move_attack/ma.rs | `ミラーコート_check_can_use` | 1 | ✓ |  | handlers/move_attack.py:3501 |
| H-ma2 | move_attack/ma.rs | `ミラーコート_modify_damage` | 1 | ✓ |  | handlers/move_attack.py:3515 |
| H-ma2 | move_attack/ma.rs | `みわくのボイス_apply_confusion_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3524 |
| H-ma2 | move_attack/ma.rs | `むしくい_steal_and_use_berry` | 1 | ✓ |  | handlers/move_attack.py:3531 |
| H-ma2 | move_attack/ma.rs | `むしのさざめき_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:3563 |
| H-ma2 | move_attack/ma.rs | `むしのていこう_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:3567 |
| H-ma2 | move_attack/ma.rs | `むねんのつるぎ_drain` | 1 | ✓ |  | handlers/move_attack.py:3571 |
| H-ma2 | move_attack/ma.rs | `ムーンフォース_lower_defender_spa` | 1 | ✓ |  | handlers/move_attack.py:3590 |
| H-ma2 | move_attack/ma.rs | `メタルバースト_check_can_use` | 1 | ✓ |  | handlers/move_attack.py:3619 |
| H-ma2 | move_attack/ma.rs | `メタルバースト_modify_damage` | 1 | ✓ |  | handlers/move_attack.py:3633 |
| H-ma2 | move_attack/ma.rs | `メテオビーム_boost_spa` | 1 | ✓ |  | handlers/move_attack.py:3652 |
| H-ma2 | move_attack/ma.rs | `メテオビーム_charge` | 1 | ✓ |  | handlers/move_attack.py:3669 |
| H-ma2 | move_attack/ma.rs | `もえつきる_fail_if_no_fire_type` | 1 | ✓ |  | handlers/move_attack.py:3695 |
| H-ma2 | move_attack/ma.rs | `もえつきる_remove_fire_type` | 1 | ✓ |  | handlers/move_attack.py:3706 |
| H-ma2 | move_attack/ma.rs | `もえつきる_thaw_attacker` | 1 | ✓ |  | handlers/move_attack.py:3717 |
| H-ma2 | move_attack/ma.rs | `もろはのずつき_recoil` | 1 | ✓ |  | handlers/move_attack.py:3732 |
| H-ma2 | move_attack/ya.rs | `やけっぱち_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3755 |
| H-ma2 | move_attack/ya.rs | `ゆきなだれ_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3764 |
| H-ma2 | move_attack/ra.rs | `ライジングボルト_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3789 |
| H-ma2 | move_attack/ra.rs | `ラスターカノン_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:3805 |
| H-ma2 | move_attack/ra.rs | `ラスターパージ_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:3809 |
| H-ma2 | move_attack/ra.rs | `リチャージ_apply` | 1 | ✓ |  | handlers/move_attack.py:3813 |
| H-ma2 | move_attack/ra.rs | `りゅうせいぐん_sharply_lower_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:3822 |
| H-ma2 | move_attack/ra.rs | `りんごさん_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:3830 |
| H-ma2 | move_attack/ra.rs | `りんしょう_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3834 |
| H-ma2 | move_attack/ra.rs | `りんしょう_record_use` | 1 | ✓ |  | handlers/move_attack.py:3844 |
| H-ma2 | move_attack/ra.rs | `リーフストーム_sharply_lower_attacker_spa` | 1 | ✓ |  | handlers/move_attack.py:3854 |
| H-ma2 | move_attack/ra.rs | `ルミナコリジョン_sharply_lower_defender_spd` | 1 | ✓ |  | handlers/move_attack.py:3858 |
| H-ma2 | move_attack/ra.rs | `レイジングブル_break_screens` | 1 | ✓ |  | handlers/move_attack.py:3862 |
| H-ma2 | move_attack/ra.rs | `レイジングブル_modify_move_type` | 1 | ✓ |  | handlers/move_attack.py:3883 |
| H-ma2 | move_attack/ra.rs | `れいとうパンチ_apply_freeze_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3894 |
| H-ma2 | move_attack/ra.rs | `れいとうビーム_apply_freeze_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3898 |
| H-ma2 | move_attack/ra.rs | `れんごく_apply_burn_to_defender` | 1 | ✓ |  | handlers/move_attack.py:3902 |
| H-ma2 | move_attack/ra.rs | `ローキック_lower_defender_spe` | 1 | ✓ |  | handlers/move_attack.py:3944 |
| H-ma2 | move_attack/wa.rs | `ワイドフォース_calc_power` | 1 | ✓ |  | handlers/move_attack.py:3948 |
| H-ma2 | move_attack/wa.rs | `ワイドブレイカー_lower_defender_atk` | 1 | ✓ |  | handlers/move_attack.py:3962 |
| H-ma2 | move_attack/wa.rs | `ワイルドボルト_recoil` | 1 | ✓ |  | handlers/move_attack.py:3966 |
| H-ma2 | move_attack/wa.rs | `わるあがき_self_damage` | 1 | ✓ | ✓ | handlers/move_attack.py:3970 |
| H-ma2 | move_attack/na.rs | `ねっさのあらし_accuracy` | 1 |  |  | handlers/move_attack.py:2534 |
| H-ma2 | move_attack/na.rs | `ねっさのあらし_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:2544 |
| H-ma2 | move_attack/na.rs | `ねんりき_apply_confusion_to_defender` | 1 |  |  | handlers/move_attack.py:2588 |
| H-ma2 | move_attack/ha.rs | `ハイドロスチーム_power_modifier` | 1 |  |  | handlers/move_attack.py:2597 |
| H-ma2 | move_attack/ha.rs | `ハイドロスチーム_thaw_attacker` | 1 |  |  | handlers/move_attack.py:2622 |
| H-ma2 | move_attack/ha.rs | `はっけい_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:2733 |
| H-ma2 | move_attack/ha.rs | `はめつのねがい_charge` | 1 |  |  | handlers/move_attack.py:2737 |
| H-ma2 | move_attack/ha.rs | `はめつのねがい_fail_check` | 1 |  |  | handlers/move_attack.py:2769 |
| H-ma2 | move_attack/ha.rs | `はるのあらし_lower_defender_atk` | 1 |  |  | handlers/move_attack.py:2835 |
| H-ma2 | move_attack/ha.rs | `バブルこうせん_lower_defender_spe` | 1 |  |  | handlers/move_attack.py:2857 |
| H-ma2 | move_attack/ha.rs | `バーンアクセル_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:2870 |
| H-ma2 | move_attack/ha.rs | `ひのこ_apply_burn_to_defender` | 1 |  |  | handlers/move_attack.py:2918 |
| H-ma2 | move_attack/ha.rs | `フォトンゲイザー_disable_defender_ability` | 1 |  |  | handlers/move_attack.py:3027 |
| H-ma2 | move_attack/ha.rs | `フォトンゲイザー_modify_move_category` | 1 |  |  | handlers/move_attack.py:3035 |
| H-ma2 | move_attack/ha.rs | `フォトンゲイザー_restore_defender_ability` | 1 |  |  | handlers/move_attack.py:3043 |
| H-ma2 | move_attack/ha.rs | `ふみつけ_apply_flinch` | 1 |  |  | handlers/move_attack.py:3095 |
| H-ma2 | move_attack/ha.rs | `フリーズボルト_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:3121 |
| H-ma2 | move_attack/ha.rs | `フルールカノン_sharply_lower_attacker_spa` | 1 |  |  | handlers/move_attack.py:3125 |
| H-ma2 | move_attack/ha.rs | `Vジェネレート_lower_attacker_def_spd_spe` | 1 |  |  | handlers/move_attack.py:3173 |
| H-ma2 | move_attack/ha.rs | `ブラッドムーン_apply_reuse_block` | 1 |  |  | handlers/move_attack.py:3211 |
| H-ma2 | move_attack/ha.rs | `プレゼント_apply_heal` | 1 |  |  | handlers/move_attack.py:3233 |
| H-ma2 | move_attack/ha.rs | `プレゼント_check_heal_full` | 1 |  |  | handlers/move_attack.py:3241 |
| H-ma2 | move_attack/ha.rs | `プレゼント_roll_outcome` | 1 |  |  | handlers/move_attack.py:3254 |
| H-ma2 | move_attack/ha.rs | `ヘドロこうげき_apply_poison_to_defender` | 1 |  |  | handlers/move_attack.py:3277 |
| H-ma2 | move_attack/ha.rs | `ホイールスピン_sharply_lower_attacker_spe` | 1 |  |  | handlers/move_attack.py:3297 |
| H-ma2 | move_attack/ha.rs | `ポイズンアクセル_apply_poison_to_defender` | 1 |  |  | handlers/move_attack.py:3373 |
| H-ma2 | move_attack/ha.rs | `ポイズンテール_apply_poison_to_defender` | 1 |  |  | handlers/move_attack.py:3377 |
| H-ma2 | move_attack/ma.rs | `マジカルアクセル_apply_confusion_to_defender` | 1 |  |  | handlers/move_attack.py:3392 |
| H-ma2 | move_attack/ma.rs | `みねうち_modify_damage` | 1 |  |  | handlers/move_attack.py:3440 |
| H-ma2 | move_attack/ma.rs | `ミラーショット_lower_defender_accuracy` | 1 |  |  | handlers/move_attack.py:3520 |
| H-ma2 | move_attack/ma.rs | `メガドレイン_drain` | 1 |  |  | handlers/move_attack.py:3599 |
| H-ma2 | move_attack/ma.rs | `めざめるダンス_modify_type` | 1 |  |  | handlers/move_attack.py:3604 |
| H-ma2 | move_attack/ma.rs | `メタルクロー_boost_attacker_atk` | 1 |  |  | handlers/move_attack.py:3615 |
| H-ma2 | move_attack/ma.rs | `メテオドライブ_disable_defender_ability` | 1 |  |  | handlers/move_attack.py:3638 |
| H-ma2 | move_attack/ma.rs | `メテオドライブ_restore_defender_ability` | 1 |  |  | handlers/move_attack.py:3646 |
| H-ma2 | move_attack/ma.rs | `もえあがるいかり_apply_flinch` | 1 |  |  | handlers/move_attack.py:3691 |
| H-ma2 | move_attack/ya.rs | `やきつくす_burn_item` | 1 |  |  | handlers/move_attack.py:3736 |
| H-ma2 | move_attack/ya.rs | `ゆめくい_drain` | 1 |  |  | handlers/move_attack.py:3775 |
| H-ma2 | move_attack/ya.rs | `ようかいえき_lower_defender_spd` | 1 |  |  | handlers/move_attack.py:3781 |
| H-ma2 | move_attack/ra.rs | `らいげき_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:3785 |
| H-ma2 | move_attack/ra.rs | `らいめいげり_lower_defender_def` | 1 |  |  | handlers/move_attack.py:3801 |
| H-ma2 | move_attack/ra.rs | `りゅうのいぶき_apply_paralysis_to_defender` | 1 |  |  | handlers/move_attack.py:3826 |
| H-ma2 | move_attack/ra.rs | `れんぞくぎり_apply_count` | 1 |  |  | handlers/move_attack.py:3906 |
| H-ma2 | move_attack/ra.rs | `れんぞくぎり_calc_power` | 1 |  |  | handlers/move_attack.py:3921 |
| H-ma2 | move_attack/ra.rs | `れんぞくぎり_reset_on_miss` | 1 |  |  | handlers/move_attack.py:3933 |
| H-ma2 | move_attack/ra.rs | `ロッククライム_apply_confusion_to_defender` | 1 |  |  | handlers/move_attack.py:3939 |
| H-ma2 | move_attack/wa.rs | `ワンダースチーム_apply_confusion_to_defender` | 1 |  |  | handlers/move_attack.py:3988 |
| H-ms1 | move_status/a.rs | `on_blow_apply` | 1 | ✓ |  | handlers/move_status.py:144 |
| H-ms1 | move_status/a.rs | `on_blow_check_switch_target` | 1 | ✓ |  | handlers/move_status.py:155 |
| H-ms1 | move_status/a.rs | `blow` | 1 | ✓ |  | handlers/move_status.py:171 |
| H-ms1 | move_status/a.rs | `アクアリング_apply` | 1 | ✓ |  | handlers/move_status.py:193 |
| H-ms1 | move_status/a.rs | `あくび_apply` | 1 | ✓ |  | handlers/move_status.py:198 |
| H-ms1 | move_status/a.rs | `あくび_can_apply` | 1 | ✓ |  | handlers/move_status.py:203 |
| H-ms1 | move_status/a.rs | `あさのひざし_heal_self` | 1 | ✓ |  | handlers/move_status.py:220 |
| H-ms1 | move_status/a.rs | `あまいかおり_lower_defender_evasion` | 1 | ✓ |  | handlers/move_status.py:238 |
| H-ms1 | move_status/a.rs | `あまえる_lower_defender_atk` | 1 | ✓ |  | handlers/move_status.py:242 |
| H-ms1 | move_status/a.rs | `あまごい_activate_weather` | 1 | ✓ |  | handlers/move_status.py:246 |
| H-ms1 | move_status/a.rs | `あやしいひかり_apply` | 1 | ✓ |  | handlers/move_status.py:250 |
| H-ms1 | move_status/a.rs | `アンコール_apply` | 1 | ✓ |  | handlers/move_status.py:273 |
| H-ms1 | move_status/a.rs | `アンコール_can_apply` | 1 | ✓ |  | handlers/move_status.py:285 |
| H-ms1 | move_status/a.rs | `いえき_apply` | 1 | ✓ |  | handlers/move_status.py:305 |
| H-ms1 | move_status/a.rs | `いえき_can_apply` | 1 | ✓ |  | handlers/move_status.py:310 |
| H-ms1 | move_status/a.rs | `いたみわけ_equalize_hp` | 1 | ✓ |  | handlers/move_status.py:328 |
| H-ms1 | move_status/a.rs | `いちゃもん_apply` | 1 | ✓ |  | handlers/move_status.py:336 |
| H-ms1 | move_status/a.rs | `いとをはく_lower_defender_spe` | 1 | ✓ |  | handlers/move_status.py:348 |
| H-ms1 | move_status/a.rs | `いのちのしずく_heal` | 1 | ✓ |  | handlers/move_status.py:353 |
| H-ms1 | move_status/a.rs | `いばる_apply` | 1 | ✓ |  | handlers/move_status.py:367 |
| H-ms1 | move_status/a.rs | `いばる_can_apply` | 1 | ✓ |  | handlers/move_status.py:374 |
| H-ms1 | move_status/a.rs | `いやしのすず_cure_ailment` | 1 | ✓ |  | handlers/move_status.py:386 |
| H-ms1 | move_status/a.rs | `いやしのねがい_apply` | 1 | ✓ |  | handlers/move_status.py:403 |
| H-ms1 | move_status/a.rs | `いやしのはどう_heal_defender` | 1 | ✓ |  | handlers/move_status.py:424 |
| H-ms1 | move_status/a.rs | `いやなおと_lower_defender_def` | 1 | ✓ |  | handlers/move_status.py:441 |
| H-ms1 | move_status/a.rs | `うそなき_lower_defender_spd` | 1 | ✓ |  | handlers/move_status.py:445 |
| H-ms1 | move_status/a.rs | `うたう_apply_sleep` | 1 | ✓ |  | handlers/move_status.py:450 |
| H-ms1 | move_status/a.rs | `うつしえ_can_apply` | 1 | ✓ |  | handlers/move_status.py:469 |
| H-ms1 | move_status/a.rs | `うつしえ_change_ability` | 1 | ✓ |  | handlers/move_status.py:493 |
| H-ms1 | move_status/a.rs | `うらみ_can_apply` | 1 | ✓ |  | handlers/move_status.py:505 |
| H-ms1 | move_status/a.rs | `うらみ_deplete_pp` | 1 | ✓ |  | handlers/move_status.py:526 |
| H-ms1 | move_status/a.rs | `エレキフィールド_activate_terrain` | 1 | ✓ |  | handlers/move_status.py:545 |
| H-ms1 | move_status/a.rs | `おいかぜ_set_side_field` | 1 | ✓ |  | handlers/move_status.py:554 |
| H-ms1 | move_status/a.rs | `おかたづけ_cleanup` | 1 | ✓ |  | handlers/move_status.py:562 |
| H-ms1 | move_status/a.rs | `おきみやげ_apply` | 1 | ✓ |  | handlers/move_status.py:574 |
| H-ms1 | move_status/a.rs | `おたけび_lower_defender_atk_spa` | 1 | ✓ |  | handlers/move_status.py:581 |
| H-ms1 | move_status/a.rs | `おだてる_apply` | 1 | ✓ |  | handlers/move_status.py:586 |
| H-ms1 | move_status/a.rs | `おだてる_can_apply` | 1 | ✓ |  | handlers/move_status.py:593 |
| H-ms1 | move_status/a.rs | `おちゃかい_force_consume_berries` | 1 | ✓ |  | handlers/move_status.py:605 |
| H-ms1 | move_status/a.rs | `おにび_apply_burn` | 1 | ✓ |  | handlers/move_status.py:629 |
| H-ms1 | move_status/a.rs | `オーロラベール_check_weather` | 1 | ✓ |  | handlers/move_status.py:633 |
| H-ms1 | move_status/a.rs | `オーロラベール_set_side_field` | 1 | ✓ |  | handlers/move_status.py:644 |
| H-ms1 | move_status/ka.rs | `かいでんぱ_lower_defender_spa` | 1 | ✓ |  | handlers/move_status.py:652 |
| H-ms1 | move_status/ka.rs | `かげぶんしん_boost_attacker_evasion` | 1 | ✓ |  | handlers/move_status.py:686 |
| H-ms1 | move_status/ka.rs | `かなしばり_apply` | 1 | ✓ |  | handlers/move_status.py:696 |
| H-ms1 | move_status/ka.rs | `かなしばり_can_apply` | 1 | ✓ |  | handlers/move_status.py:708 |
| H-ms1 | move_status/ka.rs | `からをやぶる_modify_attacker_stats` | 1 | ✓ |  | handlers/move_status.py:731 |
| H-ms1 | move_status/ka.rs | `ガードシェア_equalize_stats` | 1 | ✓ |  | handlers/move_status.py:735 |
| H-ms1 | move_status/ka.rs | `ガードスワップ_swap_ranks` | 1 | ✓ |  | handlers/move_status.py:750 |
| H-ms1 | move_status/ka.rs | `きあいだめ_apply` | 1 | ✓ |  | handlers/move_status.py:762 |
| H-ms1 | move_status/ka.rs | `きりばらい_defog` | 1 | ✓ |  | handlers/move_status.py:771 |
| H-ms1 | move_status/ka.rs | `キングシールド_apply` | 1 | ✓ |  | handlers/move_status.py:816 |
| H-ms1 | move_status/ka.rs | `きんぞくおん_lower_defender_spd` | 1 | ✓ |  | handlers/move_status.py:820 |
| H-ms1 | move_status/ka.rs | `ギアチェンジ_boost_attacker_atk_spe` | 1 | ✓ |  | handlers/move_status.py:824 |
| H-ms1 | move_status/ka.rs | `くすぐる_lower_defender_atk_def` | 1 | ✓ |  | handlers/move_status.py:829 |
| H-ms1 | move_status/ka.rs | `くろいきり_reset_all_ranks` | 1 | ✓ |  | handlers/move_status.py:834 |
| H-ms1 | move_status/ka.rs | `くろいまなざし_apply` | 1 | ✓ |  | handlers/move_status.py:853 |
| H-ms1 | move_status/ka.rs | `グラスフィールド_activate_terrain` | 1 | ✓ |  | handlers/move_status.py:858 |
| H-ms1 | move_status/ka.rs | `こうそくいどう_boost_attacker_spe` | 1 | ✓ |  | handlers/move_status.py:863 |
| H-ms1 | move_status/ka.rs | `コスモパワー_boost_attacker_def_spd` | 1 | ✓ |  | handlers/move_status.py:867 |
| H-ms1 | move_status/ka.rs | `コットンガード_boost_attacker_def` | 1 | ✓ |  | handlers/move_status.py:871 |
| H-ms1 | move_status/ka.rs | `こらえる_apply` | 1 | ✓ |  | handlers/move_status.py:875 |
| H-ms1 | move_status/ka.rs | `こわいかお_lower_defender_spe` | 1 | ✓ |  | handlers/move_status.py:880 |
| H-ms1 | move_status/ka.rs | `コートチェンジ_can_apply` | 1 | ✓ |  | handlers/move_status.py:900 |
| H-ms1 | move_status/ka.rs | `コートチェンジ_swap_fields` | 1 | ✓ |  | handlers/move_status.py:917 |
| H-ms1 | move_status/ka.rs | `ごりむちゅう_release_lock_on_ability_change` | 1 | ✓ |  | handlers/move_status.py:930 |
| H-ms1 | move_status/sa.rs | `さいきのいのり_check` | 1 | ✓ |  | handlers/move_status.py:944 |
| H-ms1 | move_status/sa.rs | `さいきのいのり_revive` | 1 | ✓ |  | handlers/move_status.py:957 |
| H-ms1 | move_status/sa.rs | `サイコフィールド_activate_terrain` | 1 | ✓ |  | handlers/move_status.py:975 |
| H-ms1 | move_status/sa.rs | `さいはい_can_apply` | 1 | ✓ |  | handlers/move_status.py:980 |
| H-ms1 | move_status/sa.rs | `さいはい_instruct` | 1 | ✓ |  | handlers/move_status.py:1003 |
| H-ms1 | move_status/sa.rs | `さいみんじゅつ_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:1041 |
| H-ms1 | move_status/sa.rs | `さむいギャグ_activate_weather_and_pivot` | 1 | ✓ |  | handlers/move_status.py:1046 |
| H-ms1 | move_status/sa.rs | `しっぽきり_apply` | 1 | ✓ |  | handlers/move_status.py:1066 |
| H-ms1 | move_status/sa.rs | `しっぽきり_check` | 1 | ✓ |  | handlers/move_status.py:1093 |
| H-ms1 | move_status/sa.rs | `しびれごな_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:1133 |
| H-ms1 | move_status/sa.rs | `しんぴのまもり_set_side_field` | 1 | ✓ |  | handlers/move_status.py:1151 |
| H-ms1 | move_status/sa.rs | `シンプルビーム_can_apply` | 1 | ✓ |  | handlers/move_status.py:1159 |
| H-ms1 | move_status/sa.rs | `シンプルビーム_change_ability` | 1 | ✓ |  | handlers/move_status.py:1184 |
| H-ms1 | move_status/sa.rs | `じこあんじ_copy_ranks` | 1 | ✓ |  | handlers/move_status.py:1190 |
| H-ms1 | move_status/sa.rs | `じこさいせい_heal_self` | 1 | ✓ |  | handlers/move_status.py:1249 |
| H-ms1 | move_status/sa.rs | `じばそうさ_boost_attacker_def_spd` | 1 | ✓ |  | handlers/move_status.py:1258 |
| H-ms1 | move_status/sa.rs | `じばそうさ_can_apply` | 1 | ✓ |  | handlers/move_status.py:1263 |
| H-ms1 | move_status/sa.rs | `じゅうでん_apply` | 1 | ✓ |  | handlers/move_status.py:1287 |
| H-ms1 | move_status/sa.rs | `じゅうりょく_activate_global_field` | 1 | ✓ |  | handlers/move_status.py:1295 |
| H-ms1 | move_status/sa.rs | `スキルスワップ_can_apply` | 1 | ✓ |  | handlers/move_status.py:1299 |
| H-ms1 | move_status/sa.rs | `スキルスワップ_swap_ability` | 1 | ✓ |  | handlers/move_status.py:1335 |
| H-ms1 | move_status/sa.rs | `すてゼリフ_modify_defender_stats_and_pivot` | 1 | ✓ |  | handlers/move_status.py:1342 |
| H-ms1 | move_status/sa.rs | `ステルスロック_set_field` | 1 | ✓ |  | handlers/move_status.py:1366 |
| H-ms1 | move_status/sa.rs | `すなあらし_activate_weather` | 1 | ✓ |  | handlers/move_status.py:1392 |
| H-ms1 | move_status/sa.rs | `スピードスワップ_swap_speed` | 1 | ✓ |  | handlers/move_status.py:1400 |
| H-ms1 | move_status/sa.rs | `すりかえ_release_choice_lock` | 1 | ✓ |  | handlers/move_status.py:1413 |
| H-ms1 | move_status/sa.rs | `すりかえ_swap_items` | 1 | ✓ |  | handlers/move_status.py:1430 |
| H-ms1 | move_status/sa.rs | `せいちょう_boost_attacker_atk_spa` | 1 | ✓ |  | handlers/move_status.py:1445 |
| H-ms1 | move_status/sa.rs | `そうでん_apply` | 1 | ✓ |  | handlers/move_status.py:1453 |
| H-ms1 | move_status/sa.rs | `そうでん_try_move` | 1 | ✓ |  | handlers/move_status.py:1458 |
| H-ms1 | move_status/sa.rs | `ソウルビート_check` | 1 | ✓ |  | handlers/move_status.py:1474 |
| H-ms1 | move_status/sa.rs | `ソウルビート_pay_hp_and_boost_all_stats` | 1 | ✓ |  | handlers/move_status.py:1490 |
| H-ms1 | move_status/ta.rs | `たくわえる_apply` | 1 | ✓ |  | handlers/move_status.py:1500 |
| H-ms1 | move_status/ta.rs | `たくわえる_check_can_use` | 1 | ✓ |  | handlers/move_status.py:1513 |
| H-ms1 | move_status/ta.rs | `たてこもる_boost_attacker_def` | 1 | ✓ |  | handlers/move_status.py:1525 |
| H-ms1 | move_status/ta.rs | `ちいさくなる_apply` | 1 | ✓ |  | handlers/move_status.py:1567 |
| H-ms1 | move_status/ta.rs | `ちからをすいとる_apply` | 1 | ✓ |  | handlers/move_status.py:1575 |
| H-ms1 | move_status/ta.rs | `ちからをすいとる_can_apply` | 1 | ✓ |  | handlers/move_status.py:1596 |
| H-ms1 | move_status/ta.rs | `ちょうのまい_modify_attacker_stats` | 1 | ✓ |  | handlers/move_status.py:1615 |
| H-ms1 | move_status/ta.rs | `ちょうはつ_apply` | 1 | ✓ |  | handlers/move_status.py:1620 |
| H-ms1 | move_status/ta.rs | `つぶらなひとみ_lower_defender_atk` | 1 | ✓ |  | handlers/move_status.py:1625 |
| H-ms1 | move_status/ta.rs | `つぼをつく_modify_attacker_stats` | 1 | ✓ |  | handlers/move_status.py:1630 |
| H-ms1 | move_status/ta.rs | `つるぎのまい_boost_attacker_atk` | 1 | ✓ |  | handlers/move_status.py:1648 |
| H-ms1 | move_status/ta.rs | `テクスチャー_apply` | 1 | ✓ |  | handlers/move_status.py:1733 |
| H-ms1 | move_status/ta.rs | `テクスチャー_can_apply` | 1 | ✓ |  | handlers/move_status.py:1746 |
| H-ms1 | move_status/ta.rs | `てっぺき_boost_attacker_def` | 1 | ✓ |  | handlers/move_status.py:1771 |
| H-ms1 | move_status/ta.rs | `てんしのキッス_apply` | 1 | ✓ |  | handlers/move_status.py:1803 |
| H-ms1 | move_status/ta.rs | `デコレーション_boost_defender_atk_spa` | 1 | ✓ |  | handlers/move_status.py:1810 |
| H-ms1 | move_status/ta.rs | `でんじは_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:1815 |
| H-ms1 | move_status/ta.rs | `でんじは_can_apply` | 1 | ✓ |  | handlers/move_status.py:1819 |
| H-ms1 | move_status/ta.rs | `でんじふゆう_apply` | 1 | ✓ |  | handlers/move_status.py:1831 |
| H-ms1 | move_status/ta.rs | `でんじふゆう_check_can_use` | 1 | ✓ |  | handlers/move_status.py:1836 |
| H-ms1 | move_status/ta.rs | `とおせんぼう_apply` | 1 | ✓ |  | handlers/move_status.py:1848 |
| H-ms1 | move_status/ta.rs | `とおぼえ_boost_attacker_atk` | 1 | ✓ |  | handlers/move_status.py:1853 |
| H-ms1 | move_status/ta.rs | `とぐろをまく_modify_attacker_stats` | 1 | ✓ |  | handlers/move_status.py:1858 |
| H-ms1 | move_status/ta.rs | `とける_boost_attacker_def` | 1 | ✓ |  | handlers/move_status.py:1862 |
| H-ms1 | move_status/ta.rs | `トリックルーム_activate_global_field` | 1 | ✓ |  | handlers/move_status.py:1866 |
| H-ms1 | move_status/ta.rs | `トーチカ_apply` | 1 | ✓ |  | handlers/move_status.py:1873 |
| H-ms1 | move_status/ta.rs | `どくどく_accuracy` | 1 | ✓ |  | handlers/move_status.py:1881 |
| H-ms1 | move_status/ta.rs | `どくどく_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:1888 |
| H-ms1 | move_status/ta.rs | `どくのいと_apply` | 1 | ✓ |  | handlers/move_status.py:1892 |
| H-ms1 | move_status/ta.rs | `どくのこな_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:1904 |
| H-ms1 | move_status/ta.rs | `どくびし_set_field` | 1 | ✓ |  | handlers/move_status.py:1908 |
| H-ms1 | move_status/ta.rs | `ドわすれ_boost_attacker_spd` | 1 | ✓ |  | handlers/move_status.py:1916 |
| H-ms1 | move_status/a.rs | `あくまのキッス_apply_ailment_to_defender` | 1 |  |  | handlers/move_status.py:215 |
| H-ms1 | move_status/a.rs | `アロマセラピー_cure_team_ailment` | 1 |  |  | handlers/move_status.py:257 |
| H-ms1 | move_status/a.rs | `えんまく_lower_defender_accuracy` | 1 |  |  | handlers/move_status.py:550 |
| H-ms1 | move_status/ka.rs | `かいふくふうじ_apply` | 1 |  |  | handlers/move_status.py:657 |
| H-ms1 | move_status/ka.rs | `かえんのまもり_apply` | 1 |  |  | handlers/move_status.py:662 |
| H-ms1 | move_status/ka.rs | `かえんのまもり_check` | 1 |  |  | handlers/move_status.py:666 |
| H-ms1 | move_status/ka.rs | `かたくなる_boost_attacker_def` | 1 |  |  | handlers/move_status.py:691 |
| H-ms1 | move_status/ka.rs | `からにこもる_boost_attacker_def` | 1 |  |  | handlers/move_status.py:727 |
| H-ms1 | move_status/ka.rs | `キノコのほうし_apply_ailment_to_defender` | 1 |  |  | handlers/move_status.py:767 |
| H-ms1 | move_status/sa.rs | `しっぽをふる_lower_defender_def` | 1 |  |  | handlers/move_status.py:1129 |
| H-ms1 | move_status/sa.rs | `しょうりのまい_modify_attacker_stats` | 1 |  |  | handlers/move_status.py:1138 |
| H-ms1 | move_status/sa.rs | `しろいきり_set_side_field` | 1 |  |  | handlers/move_status.py:1143 |
| H-ms1 | move_status/sa.rs | `ジャングルヒール_apply` | 1 |  |  | handlers/move_status.py:1274 |
| H-ms1 | move_status/sa.rs | `すなあつめ_heal_self` | 1 |  |  | handlers/move_status.py:1374 |
| H-ms1 | move_status/sa.rs | `すなかけ_lower_defender_accuracy` | 1 |  |  | handlers/move_status.py:1396 |
| H-ms1 | move_status/sa.rs | `スレッドトラップ_apply` | 1 |  |  | handlers/move_status.py:1441 |
| H-ms1 | move_status/ta.rs | `タマゴうみ_heal_self` | 1 |  |  | handlers/move_status.py:1530 |
| H-ms1 | move_status/ta.rs | `タールショット_apply` | 1 |  |  | handlers/move_status.py:1539 |
| H-ms1 | move_status/ta.rs | `ダークホール_apply_sleep` | 1 |  |  | handlers/move_status.py:1546 |
| H-ms1 | move_status/ta.rs | `ダークホール_check_species` | 1 |  |  | handlers/move_status.py:1551 |
| H-ms1 | move_status/ta.rs | `ちょうおんぱ_apply` | 1 |  |  | handlers/move_status.py:1608 |
| H-ms1 | move_status/ta.rs | `つめとぎ_boost_attacker_atk_accuracy` | 1 |  |  | handlers/move_status.py:1643 |
| H-ms1 | move_status/ta.rs | `テクスチャー2_apply` | 1 |  |  | handlers/move_status.py:1652 |
| H-ms1 | move_status/ta.rs | `テクスチャー2_can_apply` | 1 |  |  | handlers/move_status.py:1667 |
| H-ms1 | move_status/ta.rs | `テレポート_apply` | 1 |  |  | handlers/move_status.py:1775 |
| H-ms1 | move_status/ta.rs | `テレポート_check` | 1 |  |  | handlers/move_status.py:1785 |
| H-ms1 | move_status/ta.rs | `どくガス_apply_ailment_to_defender` | 1 |  |  | handlers/move_status.py:1877 |
| H-ms2 | move_status/na.rs | `なかまづくり_can_apply` | 1 | ✓ |  | handlers/move_status.py:1924 |
| H-ms2 | move_status/na.rs | `なかまづくり_change_defender_ability` | 1 | ✓ |  | handlers/move_status.py:1952 |
| H-ms2 | move_status/na.rs | `なまける_heal_self` | 1 | ✓ |  | handlers/move_status.py:1969 |
| H-ms2 | move_status/na.rs | `なみだめ_lower_defender_atk_spa` | 1 | ✓ |  | handlers/move_status.py:1978 |
| H-ms2 | move_status/na.rs | `なやみのタネ_can_apply` | 1 | ✓ |  | handlers/move_status.py:1983 |
| H-ms2 | move_status/na.rs | `なやみのタネ_change_ability` | 1 | ✓ |  | handlers/move_status.py:2010 |
| H-ms2 | move_status/na.rs | `なりきり_can_apply` | 1 | ✓ |  | handlers/move_status.py:2017 |
| H-ms2 | move_status/na.rs | `なりきり_change_ability` | 1 | ✓ |  | handlers/move_status.py:2046 |
| H-ms2 | move_status/na.rs | `にほんばれ_activate_weather` | 1 | ✓ |  | handlers/move_status.py:2058 |
| H-ms2 | move_status/na.rs | `ニードルガード_apply` | 1 | ✓ |  | handlers/move_status.py:2067 |
| H-ms2 | move_status/na.rs | `ねがいごと_can_apply` | 1 | ✓ |  | handlers/move_status.py:2072 |
| H-ms2 | move_status/na.rs | `ねがいごと_set_side_field` | 1 | ✓ |  | handlers/move_status.py:2084 |
| H-ms2 | move_status/na.rs | `ねごと_check_sleep` | 1 | ✓ |  | handlers/move_status.py:2094 |
| H-ms2 | move_status/na.rs | `ねごと_select_and_execute` | 1 | ✓ |  | handlers/move_status.py:2109 |
| H-ms2 | move_status/na.rs | `ねごと_suppress_pp` | 1 | ✓ |  | handlers/move_status.py:2164 |
| H-ms2 | move_status/na.rs | `ねばねばネット_set_side_field` | 1 | ✓ |  | handlers/move_status.py:2171 |
| H-ms2 | move_status/na.rs | `ねむりごな_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:2179 |
| H-ms2 | move_status/na.rs | `ねむる_apply` | 1 | ✓ |  | handlers/move_status.py:2183 |
| H-ms2 | move_status/na.rs | `ねむる_check` | 1 | ✓ |  | handlers/move_status.py:2209 |
| H-ms2 | move_status/na.rs | `ねむる_check_apply` | 1 | ✓ |  | handlers/move_status.py:2261 |
| H-ms2 | move_status/na.rs | `ねをはる_apply` | 1 | ✓ |  | handlers/move_status.py:2269 |
| H-ms2 | move_status/na.rs | `のみこむ_apply` | 1 | ✓ |  | handlers/move_status.py:2274 |
| H-ms2 | move_status/na.rs | `のみこむ_check_can_use` | 1 | ✓ |  | handlers/move_status.py:2288 |
| H-ms2 | move_status/na.rs | `のろい_apply` | 1 | ✓ |  | handlers/move_status.py:2303 |
| H-ms2 | move_status/na.rs | `のろい_can_apply` | 1 | ✓ |  | handlers/move_status.py:2321 |
| H-ms2 | move_status/ha.rs | `はいすいのじん_apply` | 1 | ✓ |  | handlers/move_status.py:2338 |
| H-ms2 | move_status/ha.rs | `はいすいのじん_can_apply` | 1 | ✓ |  | handlers/move_status.py:2357 |
| H-ms2 | move_status/ha.rs | `はねやすめ_heal_and_remove_flying` | 1 | ✓ |  | handlers/move_status.py:2374 |
| H-ms2 | move_status/ha.rs | `ハバネロエキス_apply` | 1 | ✓ |  | handlers/move_status.py:2394 |
| H-ms2 | move_status/ha.rs | `はらだいこ_apply` | 1 | ✓ |  | handlers/move_status.py:2404 |
| H-ms2 | move_status/ha.rs | `はらだいこ_can_apply` | 1 | ✓ |  | handlers/move_status.py:2416 |
| H-ms2 | move_status/ha.rs | `ハロウィン_apply` | 1 | ✓ |  | handlers/move_status.py:2428 |
| H-ms2 | move_status/ha.rs | `ハロウィン_can_apply` | 1 | ✓ |  | handlers/move_status.py:2433 |
| H-ms2 | move_status/ha.rs | `バトンタッチ_apply` | 1 | ✓ |  | handlers/move_status.py:2476 |
| H-ms2 | move_status/ha.rs | `バトンタッチ_check` | 1 | ✓ |  | handlers/move_status.py:2511 |
| H-ms2 | move_status/ha.rs | `パワーシェア_equalize_stats` | 1 | ✓ |  | handlers/move_status.py:2529 |
| H-ms2 | move_status/ha.rs | `パワースワップ_swap_ranks` | 1 | ✓ |  | handlers/move_status.py:2544 |
| H-ms2 | move_status/ha.rs | `パワートリック_swap_stats` | 1 | ✓ |  | handlers/move_status.py:2556 |
| H-ms2 | move_status/ha.rs | `ひかりのかべ_set_side_field` | 1 | ✓ |  | handlers/move_status.py:2570 |
| H-ms2 | move_status/ha.rs | `ひっくりかえす_invert_ranks` | 1 | ✓ |  | handlers/move_status.py:2578 |
| H-ms2 | move_status/ha.rs | `ビルドアップ_boost_attacker_atk_def` | 1 | ✓ |  | handlers/move_status.py:2600 |
| H-ms2 | move_status/ha.rs | `ファストガード_apply` | 1 | ✓ |  | handlers/move_status.py:2604 |
| H-ms2 | move_status/ha.rs | `ふういん_apply` | 1 | ✓ |  | handlers/move_status.py:2608 |
| H-ms2 | move_status/ha.rs | `フェアリーロック_activate_global_field` | 1 | ✓ |  | handlers/move_status.py:2612 |
| H-ms2 | move_status/ha.rs | `フェザーダンス_lower_defender_atk` | 1 | ✓ |  | handlers/move_status.py:2623 |
| H-ms2 | move_status/ha.rs | `ふしょくガス_remove_item` | 1 | ✓ |  | handlers/move_status.py:2627 |
| H-ms2 | move_status/ha.rs | `フラフラダンス_apply` | 1 | ✓ |  | handlers/move_status.py:2637 |
| H-ms2 | move_status/ha.rs | `へびにらみ_apply_ailment_to_defender` | 1 | ✓ |  | handlers/move_status.py:2676 |
| H-ms2 | move_status/ha.rs | `へんしん_apply` | 1 | ✓ |  | handlers/move_status.py:2680 |
| H-ms2 | move_status/ha.rs | `へんしん_can_apply` | 1 | ✓ |  | handlers/move_status.py:2687 |
| H-ms2 | move_status/ha.rs | `ほおばる_check_defense_max` | 1 | ✓ |  | handlers/move_status.py:2717 |
| H-ms2 | move_status/ha.rs | `ほおばる_check_has_berry` | 1 | ✓ |  | handlers/move_status.py:2740 |
| H-ms2 | move_status/ha.rs | `ほおばる_consume_berry_and_boost` | 1 | ✓ |  | handlers/move_status.py:2750 |
| H-ms2 | move_status/ha.rs | `ほろびのうた_apply` | 1 | ✓ |  | handlers/move_status.py:2767 |
| H-ms2 | move_status/ha.rs | `ほろびのうた_can_apply` | 1 | ✓ |  | handlers/move_status.py:2792 |
| H-ms2 | move_status/ma.rs | `まきびし_set_field` | 1 | ✓ |  | handlers/move_status.py:2809 |
| H-ms2 | move_status/ma.rs | `マジックルーム_activate_global_field` | 1 | ✓ |  | handlers/move_status.py:2817 |
| H-ms2 | move_status/ma.rs | `まねっこ_can_use` | 1 | ✓ |  | handlers/move_status.py:2824 |
| H-ms2 | move_status/ma.rs | `まねっこ_execute` | 1 | ✓ |  | handlers/move_status.py:2850 |
| H-ms2 | move_status/ma.rs | `まねっこ_suppress_pp` | 1 | ✓ |  | handlers/move_status.py:2893 |
| H-ms2 | move_status/ma.rs | `まほうのこな_apply` | 1 | ✓ |  | handlers/move_status.py:2900 |
| H-ms2 | move_status/ma.rs | `まほうのこな_can_apply` | 1 | ✓ |  | handlers/move_status.py:2905 |
| H-ms2 | move_status/ma.rs | `まもる_apply` | 1 | ✓ |  | handlers/move_status.py:2922 |
| H-ms2 | move_status/ma.rs | `まもる系_連続使用失敗チェック` | 1 | ✓ |  | handlers/move_status.py:2926 |
| H-ms2 | move_status/ma.rs | `みがわり_apply` | 1 | ✓ |  | handlers/move_status.py:2999 |
| H-ms2 | move_status/ma.rs | `みがわり_check` | 1 | ✓ |  | handlers/move_status.py:3014 |
| H-ms2 | move_status/ma.rs | `みきり_apply` | 1 | ✓ |  | handlers/move_status.py:3029 |
| H-ms2 | move_status/ma.rs | `ミストフィールド_activate_terrain` | 1 | ✓ |  | handlers/move_status.py:3033 |
| H-ms2 | move_status/ma.rs | `みずびたし_apply` | 1 | ✓ |  | handlers/move_status.py:3038 |
| H-ms2 | move_status/ma.rs | `みずびたし_can_apply` | 1 | ✓ |  | handlers/move_status.py:3043 |
| H-ms2 | move_status/ma.rs | `みちづれ_apply` | 1 | ✓ |  | handlers/move_status.py:3060 |
| H-ms2 | move_status/ma.rs | `みちづれ_連続使用失敗チェック` | 1 | ✓ |  | handlers/move_status.py:3064 |
| H-ms2 | move_status/ma.rs | `ミラータイプ_apply` | 1 | ✓ |  | handlers/move_status.py:3085 |
| H-ms2 | move_status/ma.rs | `ミラータイプ_can_apply` | 1 | ✓ |  | handlers/move_status.py:3102 |
| H-ms2 | move_status/ma.rs | `ミルクのみ_self_heal` | 1 | ✓ |  | handlers/move_status.py:3136 |
| H-ms2 | move_status/ma.rs | `めいそう_boost_attacker_spa_spd` | 1 | ✓ |  | handlers/move_status.py:3169 |
| H-ms2 | move_status/ma.rs | `メロメロ_apply` | 1 | ✓ |  | handlers/move_status.py:3173 |
| H-ms2 | move_status/ma.rs | `メロメロ_check_gender` | 1 | ✓ |  | handlers/move_status.py:3178 |
| H-ms2 | move_status/ma.rs | `もりののろい_apply` | 1 | ✓ |  | handlers/move_status.py:3194 |
| H-ms2 | move_status/ma.rs | `もりののろい_can_apply` | 1 | ✓ |  | handlers/move_status.py:3199 |
| H-ms2 | move_status/ya.rs | `やどりぎのタネ_apply` | 1 | ✓ |  | handlers/move_status.py:3211 |
| H-ms2 | move_status/ya.rs | `やどりぎのタネ_can_apply` | 1 | ✓ |  | handlers/move_status.py:3216 |
| H-ms2 | move_status/ya.rs | `ゆきげしき_activate_weather` | 1 | ✓ |  | handlers/move_status.py:3227 |
| H-ms2 | move_status/ra.rs | `リサイクル_can_apply` | 1 | ✓ |  | handlers/move_status.py:3324 |
| H-ms2 | move_status/ra.rs | `リサイクル_restore_item` | 1 | ✓ |  | handlers/move_status.py:3341 |
| H-ms2 | move_status/ra.rs | `リフレクター_set_side_field` | 1 | ✓ |  | handlers/move_status.py:3348 |
| H-ms2 | move_status/ra.rs | `りゅうのまい_boost_attacker_atk_spe` | 1 | ✓ |  | handlers/move_status.py:3356 |
| H-ms2 | move_status/ra.rs | `ロックオン_apply` | 1 | ✓ |  | handlers/move_status.py:3361 |
| H-ms2 | move_status/ra.rs | `ロックカット_boost_attacker_spe` | 1 | ✓ |  | handlers/move_status.py:3366 |
| H-ms2 | move_status/wa.rs | `ワイドガード_apply` | 1 | ✓ |  | handlers/move_status.py:3370 |
| H-ms2 | move_status/wa.rs | `わたほうし_lower_defender_spe` | 1 | ✓ |  | handlers/move_status.py:3380 |
| H-ms2 | move_status/wa.rs | `わるだくみ_boost_attacker_spa` | 1 | ✓ |  | handlers/move_status.py:3385 |
| H-ms2 | move_status/wa.rs | `ワンダールーム_activate_global_field` | 1 | ✓ |  | handlers/move_status.py:3389 |
| H-ms2 | move_status/na.rs | `ないしょばなし_lower_defender_spa` | 1 |  |  | handlers/move_status.py:1920 |
| H-ms2 | move_status/na.rs | `なかよくする_lower_defender_atk` | 1 |  |  | handlers/move_status.py:1959 |
| H-ms2 | move_status/na.rs | `なきごえ_lower_defender_atk` | 1 |  |  | handlers/move_status.py:1964 |
| H-ms2 | move_status/na.rs | `にらみつける_lower_defender_def` | 1 |  |  | handlers/move_status.py:2062 |
| H-ms2 | move_status/ha.rs | `ハートスワップ_swap_ranks` | 1 |  |  | handlers/move_status.py:2445 |
| H-ms2 | move_status/ha.rs | `フラワーヒール_heal_defender` | 1 |  |  | handlers/move_status.py:2644 |
| H-ms2 | move_status/ha.rs | `ふるいたてる_boost_attacker_atk_spa` | 1 |  |  | handlers/move_status.py:2661 |
| H-ms2 | move_status/ha.rs | `ブレイブチャージ_apply` | 1 |  |  | handlers/move_status.py:2666 |
| H-ms2 | move_status/ha.rs | `ほたるび_boost_attacker_spa` | 1 |  |  | handlers/move_status.py:2762 |
| H-ms2 | move_status/ha.rs | `ぼうぎょしれい_boost_attacker_def_spd` | 1 |  |  | handlers/move_status.py:2804 |
| H-ms2 | move_status/ma.rs | `まるくなる_apply` | 1 |  |  | handlers/move_status.py:2952 |
| H-ms2 | move_status/ma.rs | `みかづきのいのり_apply` | 1 |  |  | handlers/move_status.py:2960 |
| H-ms2 | move_status/ma.rs | `みかづきのまい_apply` | 1 |  |  | handlers/move_status.py:2975 |
| H-ms2 | move_status/ma.rs | `みかづきのまい_can_apply` | 1 |  |  | handlers/move_status.py:2987 |
| H-ms2 | move_status/ma.rs | `みをけずる_apply` | 1 |  |  | handlers/move_status.py:3147 |
| H-ms2 | move_status/ma.rs | `みをけずる_can_apply` | 1 |  |  | handlers/move_status.py:3157 |
| H-ms2 | move_status/ya.rs | `ゆびをふる_select_and_execute` | 1 |  |  | handlers/move_status.py:3250 |
| H-ms2 | move_status/ya.rs | `ゆびをふる_suppress_pp` | 1 |  |  | handlers/move_status.py:3302 |
| H-ms2 | move_status/ya.rs | `ゆめくい_check_sleep` | 1 |  |  | handlers/move_status.py:3309 |
| H-vf | volatile.rs | `check_trapped_not_ghost` | 1 | ✓ |  | handlers/volatile.py:43 |
| H-vf | volatile.rs | `force_command` | 1 | ✓ |  | handlers/volatile.py:86 |
| H-vf | volatile.rs | `アクアリング_self_heal` | 1 | ✓ |  | handlers/volatile.py:157 |
| H-vf | volatile.rs | `あなをほる_boost_power` | 1 | ✓ |  | handlers/volatile.py:165 |
| H-vf | volatile.rs | `あなをほる_can_hit_hidden_target` | 1 | ✓ |  | handlers/volatile.py:172 |
| H-vf | volatile.rs | `あなをほる_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:177 |
| H-vf | volatile.rs | `あばれる_tick` | 1 | ✓ |  | handlers/volatile.py:182 |
| H-vf | volatile.rs | `あめまみれ_turn_end` | 1 | ✓ |  | handlers/volatile.py:209 |
| H-vf | volatile.rs | `アンコール_modify_move` | 1 | ✓ |  | handlers/volatile.py:229 |
| H-vf | volatile.rs | `アンコール_restrict_commands` | 1 | ✓ |  | handlers/volatile.py:257 |
| H-vf | volatile.rs | `アンコール_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:261 |
| H-vf | volatile.rs | `いちゃもん_modify_command_options` | 1 | ✓ |  | handlers/volatile.py:265 |
| H-vf | volatile.rs | `うちおとす_check_floating` | 1 | ✓ |  | handlers/volatile.py:288 |
| H-vf | volatile.rs | `エレクトロビーム_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:302 |
| H-vf | volatile.rs | `かいふくふうじ_block_heal` | 1 | ✓ |  | handlers/volatile.py:338 |
| H-vf | volatile.rs | `かいふくふうじ_modify_command_options` | 1 | ✓ |  | handlers/volatile.py:364 |
| H-vf | volatile.rs | `かいふくふうじ_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:389 |
| H-vf | volatile.rs | `かいふくふうじ_try_action` | 1 | ✓ |  | handlers/volatile.py:393 |
| H-vf | volatile.rs | `かなしばり_modify_command_options` | 1 | ✓ |  | handlers/volatile.py:426 |
| H-vf | volatile.rs | `かなしばり_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:448 |
| H-vf | volatile.rs | `かなしばり_try_action` | 1 | ✓ |  | handlers/volatile.py:452 |
| H-vf | volatile.rs | `きゅうしょアップ_boost_critical_rank` | 1 | ✓ |  | handlers/volatile.py:473 |
| H-vf | volatile.rs | `きょけんとつげき_double_damage` | 1 | ✓ |  | handlers/volatile.py:488 |
| H-vf | volatile.rs | `きょけんとつげき_guaranteed_hit` | 1 | ✓ |  | handlers/volatile.py:496 |
| H-vf | volatile.rs | `きょけんとつげき_remove` | 1 | ✓ |  | handlers/volatile.py:501 |
| H-vf | volatile.rs | `キングシールド_protect` | 1 | ✓ |  | handlers/volatile.py:506 |
| H-vf | volatile.rs | `キングシールド_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:511 |
| H-vf | volatile.rs | `くちばしキャノン_burn_on_contact` | 1 | ✓ |  | handlers/volatile.py:515 |
| H-vf | volatile.rs | `くちばしキャノン_end_heating` | 2 | ✓ |  | handlers/volatile.py:526 |
| H-vf | volatile.rs | `こだわり_restrict_commands` | 1 | ✓ |  | handlers/volatile.py:537 |
| H-vf | volatile.rs | `こらえる_endure` | 1 | ✓ |  | handlers/volatile.py:541 |
| H-vf | volatile.rs | `こらえる_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:556 |
| H-vf | volatile.rs | `ころがる_boost_power` | 1 | ✓ |  | handlers/volatile.py:560 |
| H-vf | volatile.rs | `ころがる_check_interrupt` | 1 | ✓ |  | handlers/volatile.py:573 |
| H-vf | volatile.rs | `こんらん_try_action` | 1 | ✓ |  | handlers/volatile.py:585 |
| H-vf | volatile.rs | `ゴッドバード_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:637 |
| H-vf | volatile.rs | `さわぐ_apply_to_new_opponent` | 1 | ✓ |  | handlers/volatile.py:642 |
| H-vf | volatile.rs | `さわぐ_prevent_sleep` | 1 | ✓ |  | handlers/volatile.py:659 |
| H-vf | volatile.rs | `さわぐ_remove_さわがしい` | 1 | ✓ |  | handlers/volatile.py:680 |
| H-vf | volatile.rs | `さわぐ_start` | 1 | ✓ |  | handlers/volatile.py:695 |
| H-vf | volatile.rs | `さわぐ_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:716 |
| H-vf | volatile.rs | `しおづけ_damage` | 1 | ✓ |  | handlers/volatile.py:720 |
| H-vf | volatile.rs | `シャドーダイブ_can_hit_hidden_target` | 1 | ✓ |  | handlers/volatile.py:743 |
| H-vf | volatile.rs | `シャドーダイブ_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:748 |
| H-vf | volatile.rs | `じごくづき_restrict_commands` | 1 | ✓ |  | handlers/volatile.py:753 |
| H-vf | volatile.rs | `じごくづき_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:774 |
| H-vf | volatile.rs | `じごくづき_try_action` | 1 | ✓ |  | handlers/volatile.py:778 |
| H-vf | volatile.rs | `じゅうでん_boost_electric` | 1 | ✓ |  | handlers/volatile.py:789 |
| H-vf | volatile.rs | `そうでん_move_type` | 1 | ✓ |  | handlers/volatile.py:815 |
| H-vf | volatile.rs | `そうでん_turn_end` | 1 | ✓ |  | handlers/volatile.py:825 |
| H-vf | volatile.rs | `そらをとぶ_boost_power` | 1 | ✓ |  | handlers/volatile.py:831 |
| H-vf | volatile.rs | `そらをとぶ_can_hit_hidden_target` | 1 | ✓ |  | handlers/volatile.py:838 |
| H-vf | volatile.rs | `そらをとぶ_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:843 |
| H-vf | volatile.rs | `ソーラービーム_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:848 |
| H-vf | volatile.rs | `ソーラーブレード_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:853 |
| H-vf | volatile.rs | `ダイビング_boost_power` | 1 | ✓ |  | handlers/volatile.py:874 |
| H-vf | volatile.rs | `ダイビング_can_hit_hidden_target` | 1 | ✓ |  | handlers/volatile.py:881 |
| H-vf | volatile.rs | `ダイビング_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:886 |
| H-vf | volatile.rs | `ちいさくなる_boost_power` | 1 | ✓ |  | handlers/volatile.py:891 |
| H-vf | volatile.rs | `ちいさくなる_guaranteed_hit` | 1 | ✓ |  | handlers/volatile.py:907 |
| H-vf | volatile.rs | `ちょうはつ_modify_command_options` | 1 | ✓ |  | handlers/volatile.py:923 |
| H-vf | volatile.rs | `ちょうはつ_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:944 |
| H-vf | volatile.rs | `ちょうはつ_try_action` | 1 | ✓ |  | handlers/volatile.py:948 |
| H-vf | volatile.rs | `デカハンマー_modify_command_options` | 1 | ✓ |  | handlers/volatile.py:968 |
| H-vf | volatile.rs | `デカハンマー_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:983 |
| H-vf | volatile.rs | `でんじふゆう_check_floating` | 1 | ✓ |  | handlers/volatile.py:988 |
| H-vf | volatile.rs | `でんじふゆう_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:993 |
| H-vf | volatile.rs | `とくせいなし_disable_ability` | 1 | ✓ |  | handlers/volatile.py:997 |
| H-vf | volatile.rs | `とくせいなし_enable_ability` | 1 | ✓ |  | handlers/volatile.py:1003 |
| H-vf | volatile.rs | `トーチカ_protect` | 1 | ✓ |  | handlers/volatile.py:1027 |
| H-vf | volatile.rs | `トーチカ_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1032 |
| H-vf | volatile.rs | `にげられない_remove_on_foe_switch` | 1 | ✓ |  | handlers/volatile.py:1036 |
| H-vf | volatile.rs | `ニードルガード_protect` | 1 | ✓ |  | handlers/volatile.py:1065 |
| H-vf | volatile.rs | `ニードルガード_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1070 |
| H-vf | volatile.rs | `ねむけ_remove_and_apply_sleep` | 1 | ✓ |  | handlers/volatile.py:1074 |
| H-vf | volatile.rs | `ねむけ_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:1107 |
| H-vf | volatile.rs | `ねをはる_block_blow` | 1 | ✓ |  | handlers/volatile.py:1111 |
| H-vf | volatile.rs | `ねをはる_check_floating` | 1 | ✓ |  | handlers/volatile.py:1116 |
| H-vf | volatile.rs | `ねをはる_self_heal` | 1 | ✓ |  | handlers/volatile.py:1121 |
| H-vf | volatile.rs | `のろい_damage` | 1 | ✓ |  | handlers/volatile.py:1131 |
| H-vf | volatile.rs | `はねやすめ_remove_flying` | 1 | ✓ |  | handlers/volatile.py:1146 |
| H-vf | volatile.rs | `はねやすめ_restore_flying` | 1 | ✓ |  | handlers/volatile.py:1154 |
| H-vf | volatile.rs | `ハロウィン_add_type` | 1 | ✓ |  | handlers/volatile.py:1163 |
| H-vf | volatile.rs | `ハロウィン_remove_type` | 1 | ✓ |  | handlers/volatile.py:1170 |
| H-vf | volatile.rs | `バインド_damage` | 1 | ✓ |  | handlers/volatile.py:1185 |
| H-vf | volatile.rs | `バインド_remove` | 1 | ✓ |  | handlers/volatile.py:1224 |
| H-vf | volatile.rs | `ひるみ_block_action` | 1 | ✓ |  | handlers/volatile.py:1240 |
| H-vf | volatile.rs | `ひるみ_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1258 |
| H-vf | volatile.rs | `ファストガード_protect` | 1 | ✓ |  | handlers/volatile.py:1335 |
| H-vf | volatile.rs | `ファストガード_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1348 |
| H-vf | volatile.rs | `ふういん_try_action` | 1 | ✓ |  | handlers/volatile.py:1352 |
| H-vf | volatile.rs | `ほろびのうた_faint` | 1 | ✓ |  | handlers/volatile.py:1388 |
| H-vf | volatile.rs | `ほろびのうた_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:1412 |
| H-vf | volatile.rs | `まほうのこな_clear_type` | 1 | ✓ |  | handlers/volatile.py:1426 |
| H-vf | volatile.rs | `まほうのこな_set_type` | 1 | ✓ |  | handlers/volatile.py:1440 |
| H-vf | volatile.rs | `まもる_protect` | 1 | ✓ |  | handlers/volatile.py:1447 |
| H-vf | volatile.rs | `まもる_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1452 |
| H-vf | volatile.rs | `みがわり_block_damage` | 1 | ✓ |  | handlers/volatile.py:1476 |
| H-vf | volatile.rs | `みがわり_immune` | 1 | ✓ |  | handlers/volatile.py:1502 |
| H-vf | volatile.rs | `みずびたし_clear_type` | 1 | ✓ |  | handlers/volatile.py:1517 |
| H-vf | volatile.rs | `みずびたし_set_type` | 1 | ✓ |  | handlers/volatile.py:1533 |
| H-vf | volatile.rs | `みちづれ_faint` | 1 | ✓ |  | handlers/volatile.py:1540 |
| H-vf | volatile.rs | `みちづれ_remove` | 1 | ✓ |  | handlers/volatile.py:1551 |
| H-vf | volatile.rs | `めいちゅうアップ_boost_accuracy` | 1 | ✓ |  | handlers/volatile.py:1556 |
| H-vf | volatile.rs | `めいちゅうアップ_clear_after_move` | 1 | ✓ |  | handlers/volatile.py:1568 |
| H-vf | volatile.rs | `メテオビーム_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1591 |
| H-vf | volatile.rs | `メロメロ_try_action` | 1 | ✓ |  | handlers/volatile.py:1596 |
| H-vf | volatile.rs | `もらいび_modify_power` | 1 | ✓ |  | handlers/volatile.py:1628 |
| H-vf | volatile.rs | `もりののろい_add_type` | 1 | ✓ |  | handlers/volatile.py:1638 |
| H-vf | volatile.rs | `もりののろい_remove_type` | 1 | ✓ |  | handlers/volatile.py:1645 |
| H-vf | volatile.rs | `やどりぎのタネ_drain_hp` | 1 | ✓ |  | handlers/volatile.py:1660 |
| H-vf | volatile.rs | `リチャージ_block_action` | 1 | ✓ |  | handlers/volatile.py:1673 |
| H-vf | volatile.rs | `ロックオン_guarantee_hit` | 1 | ✓ |  | handlers/volatile.py:1692 |
| H-vf | volatile.rs | `ロックオン_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1706 |
| H-vf | volatile.rs | `ロックオン_tick_volatile` | 1 | ✓ |  | handlers/volatile.py:1713 |
| H-vf | volatile.rs | `ワイドガード_protect` | 1 | ✓ |  | handlers/volatile.py:1717 |
| H-vf | volatile.rs | `ワイドガード_remove_volatile` | 1 | ✓ |  | handlers/volatile.py:1729 |
| H-vf | volatile.rs | `おんねん_deplete_attacking_move_pp` | 1 |  |  | handlers/volatile.py:307 |
| H-vf | volatile.rs | `おんねん_remove_volatile` | 1 |  |  | handlers/volatile.py:334 |
| H-vf | volatile.rs | `かえんのまもり_protect` | 1 |  |  | handlers/volatile.py:417 |
| H-vf | volatile.rs | `かえんのまもり_remove_volatile` | 1 |  |  | handlers/volatile.py:422 |
| H-vf | volatile.rs | `コールドフレア_remove_volatile` | 1 |  |  | handlers/volatile.py:632 |
| H-vf | volatile.rs | `スレッドトラップ_protect` | 1 |  |  | handlers/volatile.py:806 |
| H-vf | volatile.rs | `スレッドトラップ_remove_volatile` | 1 |  |  | handlers/volatile.py:811 |
| H-vf | volatile.rs | `タールショット_boost_fire` | 1 |  |  | handlers/volatile.py:858 |
| H-vf | volatile.rs | `フリーズボルト_remove_volatile` | 1 |  |  | handlers/volatile.py:1363 |
| H-vf | volatile.rs | `ブラッドムーン_modify_command_options` | 1 |  |  | handlers/volatile.py:1368 |
| H-vf | volatile.rs | `ブラッドムーン_tick_volatile` | 1 |  |  | handlers/volatile.py:1383 |
| H-vf | volatile.rs | `マジックコート_reflect` | 1 |  |  | handlers/volatile.py:1416 |
| H-vf | volatile.rs | `マジックコート_turn_end` | 1 |  |  | handlers/volatile.py:1421 |
| H-vf | volatile.rs | `まるくなる_boost_power` | 1 |  |  | handlers/volatile.py:1456 |
| H-vf | volatile.rs | `れんぞくぎり_reset_on_turn_end` | 1 |  |  | handlers/volatile.py:1684 |
| lead | ability/common.rs | `announce_ability_triggered` | 3 | ✓ | ✓ | handlers/ability.py:108 |
| lead | ability/common.rs | `prevent_poison_ailment` | 1 | ✓ | ✓ | handlers/ability.py:1399 |
| lead | ability/common.rs | `prevent_paralysis_ailment` | 1 | ✓ | ✓ | handlers/ability.py:1402 |
| lead | ability/common.rs | `prevent_burn_ailment` | 1 | ✓ | ✓ | handlers/ability.py:1405 |
| lead | ability/common.rs | `prevent_sleep_ailment` | 1 | ✓ | ✓ | handlers/ability.py:1408 |
| lead | ability/common.rs | `prevent_freeze_ailment` | 1 | ✓ | ✓ | handlers/ability.py:1411 |
| lead | common.rs | `gravity_restricted_fail` | 1 | ✓ | ✓ | handlers/move.py:186 |
| lead | common.rs | `charge_into_volatile` | 9 | ✓ | ✓ | handlers/move.py:201 |
| lead | common.rs | `suppress_pp_on_charge_continuation` | 13 | ✓ | ✓ | handlers/move.py:228 |
| lead | move_attack/common.rs | `ohko_damage` | 1 | ✓ | ✓ | handlers/move_attack.py:52 |
| lead | move_attack/common.rs | `half_damage` | 1 | ✓ | ✓ | handlers/move_attack.py:56 |
| lead | move_attack/common.rs | `reduce_damage_in_double_battle` | 1 | ✓ | ✓ | handlers/move_attack.py:60 |
| lead | move_attack/common.rs | `level_fixed_damage` | 1 | ✓ | ✓ | handlers/move_attack.py:2705 |
| P6 | lethal/ (Phase 6) | `_apply_bind` | L | ✓ |  | handlers/lethal.py:105 |
| P6 | lethal/ (Phase 6) | `level_fixed_damage` | L | ✓ |  | handlers/lethal.py:182 |
| P6 | lethal/ (Phase 6) | `half_damage` | L | ✓ |  | handlers/lethal.py:194 |
| P6 | lethal/ (Phase 6) | `ohko_damage` | L | ✓ |  | handlers/lethal.py:205 |
| P6 | lethal/ (Phase 6) | `アイスボディ_heal` | L | ✓ |  | handlers/lethal.py:228 |
| P6 | lethal/ (Phase 6) | `アクアリング_heal` | L | ✓ |  | handlers/lethal.py:235 |
| P6 | lethal/ (Phase 6) | `Gのちから_lower_def` | L | ✓ |  | handlers/lethal.py:240 |
| P6 | lethal/ (Phase 6) | `アシッドボム_reduce_spd` | L | ✓ |  | handlers/lethal.py:247 |
| P6 | lethal/ (Phase 6) | `あめうけざら_heal` | L | ✓ |  | handlers/lethal.py:294 |
| P6 | lethal/ (Phase 6) | `イトケのみ_resist_water` | L | ✓ |  | handlers/lethal.py:357 |
| P6 | lethal/ (Phase 6) | `いのちがけ_modify_damage` | L | ✓ |  | handlers/lethal.py:362 |
| P6 | lethal/ (Phase 6) | `うたかたのアリア_cure_defender_burn` | L | ✓ |  | handlers/lethal.py:389 |
| P6 | lethal/ (Phase 6) | `ウタンのみ_resist_psychic` | L | ✓ |  | handlers/lethal.py:397 |
| P6 | lethal/ (Phase 6) | `エレクトロビーム_boost_spa` | L | ✓ |  | handlers/lethal.py:402 |
| P6 | lethal/ (Phase 6) | `オッカのみ_resist_fire` | L | ✓ |  | handlers/lethal.py:409 |
| P6 | lethal/ (Phase 6) | `オボンのみ_heal` | L | ✓ |  | handlers/lethal.py:414 |
| P6 | lethal/ (Phase 6) | `おやこあい_boost_damage` | L | ✓ |  | handlers/lethal.py:433 |
| P6 | lethal/ (Phase 6) | `オレンのみ_heal` | L | ✓ |  | handlers/lethal.py:479 |
| P6 | lethal/ (Phase 6) | `オーバーヒート_lower_attacker_spa` | L | ✓ |  | handlers/lethal.py:484 |
| P6 | lethal/ (Phase 6) | `カウンター_modify_damage` | L | ✓ |  | handlers/lethal.py:490 |
| P6 | lethal/ (Phase 6) | `カシブのみ_resist_ghost` | L | ✓ |  | handlers/lethal.py:508 |
| P6 | lethal/ (Phase 6) | `かんそうはだ_weather_hp` | L | ✓ |  | handlers/lethal.py:513 |
| P6 | lethal/ (Phase 6) | `がむしゃら_modify_damage` | L | ✓ |  | handlers/lethal.py:523 |
| P6 | lethal/ (Phase 6) | `がんじょう_survive_lethal` | L | ✓ |  | handlers/lethal.py:539 |
| P6 | lethal/ (Phase 6) | `きあいのタスキ_survive_ohko` | L | ✓ |  | handlers/lethal.py:547 |
| P6 | lethal/ (Phase 6) | `キラースピン_apply_どく` | L | ✓ |  | handlers/lethal.py:557 |
| P6 | lethal/ (Phase 6) | `クリアスモッグ_reset_defender_rank` | L | ✓ |  | handlers/lethal.py:565 |
| P6 | lethal/ (Phase 6) | `グラスフィールド_heal` | L | ✓ |  | handlers/lethal.py:581 |
| P6 | lethal/ (Phase 6) | `ゴールドラッシュ_lower_spa` | L | ✓ |  | handlers/lethal.py:595 |
| P6 | lethal/ (Phase 6) | `サイコノイズ_apply_volatile` | L | ✓ |  | handlers/lethal.py:601 |
| P6 | lethal/ (Phase 6) | `サンパワー_take_sun_damage` | L | ✓ |  | handlers/lethal.py:615 |
| P6 | lethal/ (Phase 6) | `しおづけ_apply_volatile` | L | ✓ |  | handlers/lethal.py:622 |
| P6 | lethal/ (Phase 6) | `しおづけ_damage` | L | ✓ |  | handlers/lethal.py:630 |
| P6 | lethal/ (Phase 6) | `しっとのほのお_apply_burn_to_defender` | L | ✓ |  | handlers/lethal.py:639 |
| P6 | lethal/ (Phase 6) | `シュカのみ_resist_ground` | L | ✓ |  | handlers/lethal.py:647 |
| P6 | lethal/ (Phase 6) | `じきゅうりょく_boost_def` | L | ✓ |  | handlers/lethal.py:659 |
| P6 | lethal/ (Phase 6) | `すなあらし_damage` | L | ✓ |  | handlers/lethal.py:667 |
| P6 | lethal/ (Phase 6) | `ソクノのみ_resist_electric` | L | ✓ |  | handlers/lethal.py:679 |
| P6 | lethal/ (Phase 6) | `たべのこし_heal` | L | ✓ |  | handlers/lethal.py:684 |
| P6 | lethal/ (Phase 6) | `タンガのみ_resist_bug` | L | ✓ |  | handlers/lethal.py:730 |
| P6 | lethal/ (Phase 6) | `チャージビーム_boost_spa` | L | ✓ |  | handlers/lethal.py:735 |
| P6 | lethal/ (Phase 6) | `どく_damage` | L | ✓ |  | handlers/lethal.py:751 |
| P6 | lethal/ (Phase 6) | `なげつける_apply_item_effect` | L | ✓ |  | handlers/lethal.py:762 |
| P6 | lethal/ (Phase 6) | `ナモのみ_resist_dark` | L | ✓ |  | handlers/lethal.py:848 |
| P6 | lethal/ (Phase 6) | `ねをはる_heal` | L | ✓ |  | handlers/lethal.py:853 |
| P6 | lethal/ (Phase 6) | `のろい_damage` | L | ✓ |  | handlers/lethal.py:858 |
| P6 | lethal/ (Phase 6) | `はきだす_reset_stockpile` | L | ✓ |  | handlers/lethal.py:864 |
| P6 | lethal/ (Phase 6) | `ハバンのみ_resist_dragon` | L | ✓ |  | handlers/lethal.py:883 |
| P6 | lethal/ (Phase 6) | `バインド_damage` | L | ✓ |  | handlers/lethal.py:888 |
| P6 | lethal/ (Phase 6) | `ばかぢから_lower_atk_def` | L | ✓ |  | handlers/lethal.py:897 |
| P6 | lethal/ (Phase 6) | `ばけのかわ_block_damage` | L | ✓ |  | handlers/lethal.py:904 |
| P6 | lethal/ (Phase 6) | `バコウのみ_resist_flying` | L | ✓ |  | handlers/lethal.py:934 |
| P6 | lethal/ (Phase 6) | `ビアーのみ_resist_poison` | L | ✓ |  | handlers/lethal.py:944 |
| P6 | lethal/ (Phase 6) | `フレアソング_boost_spa` | L | ✓ |  | handlers/lethal.py:960 |
| P6 | lethal/ (Phase 6) | `ほうふく_modify_damage` | L | ✓ |  | handlers/lethal.py:973 |
| P6 | lethal/ (Phase 6) | `ホズのみ_resist_normal` | L | ✓ |  | handlers/lethal.py:989 |
| P6 | lethal/ (Phase 6) | `ほのおのまい_boost_spa` | L | ✓ |  | handlers/lethal.py:994 |
| P6 | lethal/ (Phase 6) | `ほのおのムチ_lower_def` | L | ✓ |  | handlers/lethal.py:1001 |
| P6 | lethal/ (Phase 6) | `ポイズンヒール_heal` | L | ✓ |  | handlers/lethal.py:1008 |
| P6 | lethal/ (Phase 6) | `ミラーコート_modify_damage` | L | ✓ |  | handlers/lethal.py:1049 |
| P6 | lethal/ (Phase 6) | `みわくのボイス_apply_confusion_to_defender` | L | ✓ |  | handlers/lethal.py:1065 |
| P6 | lethal/ (Phase 6) | `メタルバースト_modify_damage` | L | ✓ |  | handlers/lethal.py:1077 |
| P6 | lethal/ (Phase 6) | `メテオビーム_boost_spa` | L | ✓ |  | handlers/lethal.py:1091 |
| P6 | lethal/ (Phase 6) | `もうどく_damage` | L | ✓ |  | handlers/lethal.py:1098 |
| P6 | lethal/ (Phase 6) | `やけど_damage` | L | ✓ |  | handlers/lethal.py:1114 |
| P6 | lethal/ (Phase 6) | `ヤチェのみ_resist_ice` | L | ✓ |  | handlers/lethal.py:1120 |
| P6 | lethal/ (Phase 6) | `やどりぎのタネ_damage` | L | ✓ |  | handlers/lethal.py:1125 |
| P6 | lethal/ (Phase 6) | `ヨプのみ_resist_fighting` | L | ✓ |  | handlers/lethal.py:1131 |
| P6 | lethal/ (Phase 6) | `ヨロギのみ_resist_rock` | L | ✓ |  | handlers/lethal.py:1136 |
| P6 | lethal/ (Phase 6) | `りゅうせいぐん_lower_spa` | L | ✓ |  | handlers/lethal.py:1141 |
| P6 | lethal/ (Phase 6) | `リリバのみ_resist_steel` | L | ✓ |  | handlers/lethal.py:1147 |
| P6 | lethal/ (Phase 6) | `りんごさん_lower_spd` | L | ✓ |  | handlers/lethal.py:1152 |
| P6 | lethal/ (Phase 6) | `リンドのみ_resist_grass` | L | ✓ |  | handlers/lethal.py:1159 |
| P6 | lethal/ (Phase 6) | `ルミナコリジョン_lower_spd` | L | ✓ |  | handlers/lethal.py:1164 |
| P6 | lethal/ (Phase 6) | `れんごく_apply_やけど` | L | ✓ |  | handlers/lethal.py:1171 |
| P6 | lethal/ (Phase 6) | `ロゼルのみ_resist_fairy` | L | ✓ |  | handlers/lethal.py:1179 |
| P6 | lethal/ (Phase 6) | `アッキのみ_boost_def` | L |  |  | handlers/lethal.py:253 |
| P6 | lethal/ (Phase 6) | `イアのみ_heal` | L |  |  | handlers/lethal.py:301 |
| P6 | lethal/ (Phase 6) | `Vジェネレート_lower_attacker_def_spd_spe` | L |  |  | handlers/lethal.py:306 |
| P6 | lethal/ (Phase 6) | `いじげんラッシュ_lower_attacker_def` | L |  |  | handlers/lethal.py:315 |
| P6 | lethal/ (Phase 6) | `ウイのみ_heal` | L |  |  | handlers/lethal.py:384 |
| P6 | lethal/ (Phase 6) | `くろいヘドロ_recover_or_damage` | L |  |  | handlers/lethal.py:572 |
| P6 | lethal/ (Phase 6) | `グロウパンチ_boost_attacker_atk` | L |  |  | handlers/lethal.py:588 |
| P6 | lethal/ (Phase 6) | `サイコブースト_lower_spa` | L |  |  | handlers/lethal.py:609 |
| P6 | lethal/ (Phase 6) | `しんぴのちから_boost_spa` | L |  |  | handlers/lethal.py:652 |
| P6 | lethal/ (Phase 6) | `タラプのみ_boost_spd` | L |  |  | handlers/lethal.py:689 |
| P6 | lethal/ (Phase 6) | `テラバースト_lower_attacker_atk_spa` | L |  |  | handlers/lethal.py:742 |
| P6 | lethal/ (Phase 6) | `バンジのみ_heal` | L |  |  | handlers/lethal.py:939 |
| P6 | lethal/ (Phase 6) | `フィラのみ_heal` | L |  |  | handlers/lethal.py:949 |
| P6 | lethal/ (Phase 6) | `フルールカノン_lower_spa` | L |  |  | handlers/lethal.py:954 |
| P6 | lethal/ (Phase 6) | `ホイールスピン_sharply_lower_attacker_spe` | L |  |  | handlers/lethal.py:967 |
| P6 | lethal/ (Phase 6) | `マゴのみ_heal` | L |  |  | handlers/lethal.py:1015 |
| P6 | lethal/ (Phase 6) | `みねうち_modify_damage` | L |  |  | handlers/lethal.py:1020 |
