//! 文字列 ↔ ID・TeamSpec・Command の変換を一本化 (PHASE4_5 §3.3)。所有: S5-PY。
//!
//! 日本語名、`""` = None。差分テストの MonSpec (JSON) 解析 (`mon_from_json`/`option_from_json`) もここに置く。

use fj_core::fj_data::{
    Ability, Ailment, GlobalField, Item, Move, Nature, SideField, Species, Terrain, Type, Weather,
};
use fj_core::log::json::J;
use fj_core::{
    BattleOption, Command, CriticalMode, DamageRoll, EstimateEvs, Gender, HpPolicy,
    ObservationEstimate, Pokemon, PokemonBuild, Stat,
};
use fj_search::{Belief, BeliefBuild};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString};

use crate::errors::unknown_name;

fn bad(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

// ---------------------------------------------------------------- 名前 → ID

pub fn species(name: &str) -> PyResult<Species> {
    Species::from_name(name).ok_or_else(|| unknown_name("種族", name))
}
pub fn move_id(name: &str) -> PyResult<Move> {
    Move::from_name(name).ok_or_else(|| unknown_name("技", name))
}
/// `""` → `Item::None`。
pub fn item(name: &str) -> PyResult<Item> {
    if name.is_empty() {
        return Ok(Item::None);
    }
    Item::from_name(name).ok_or_else(|| unknown_name("道具", name))
}
/// `""` → `Ability::None`。
pub fn ability(name: &str) -> PyResult<Ability> {
    if name.is_empty() {
        return Ok(Ability::None);
    }
    Ability::from_name(name).ok_or_else(|| unknown_name("特性", name))
}
/// `""` → まじめ (bot の正規化と同じ)。
pub fn nature(name: &str) -> PyResult<Nature> {
    if name.is_empty() {
        return Ok(Nature::Serious);
    }
    Nature::from_name(name).ok_or_else(|| unknown_name("性格", name))
}
pub fn type_id(name: &str) -> PyResult<Type> {
    match Type::from_name(name) {
        Some(t) if t != Type::None => Ok(t),
        _ => Err(unknown_name("タイプ", name)),
    }
}
/// `""` → `Ailment::None`。
pub fn ailment(name: &str) -> PyResult<Ailment> {
    if name.is_empty() {
        return Ok(Ailment::None);
    }
    Ailment::from_name(name).ok_or_else(|| unknown_name("状態異常", name))
}
/// 揮発性状態名 (jpoke のキー)。
pub fn volatile(name: &str) -> PyResult<fj_core::fj_data::Volatile> {
    fj_core::fj_data::Volatile::from_name(name).ok_or_else(|| unknown_name("揮発性状態", name))
}
pub fn weather(name: &str) -> PyResult<Weather> {
    if name.is_empty() {
        return Ok(Weather::None);
    }
    Weather::from_name(name).ok_or_else(|| unknown_name("天候", name))
}
pub fn terrain(name: &str) -> PyResult<Terrain> {
    if name.is_empty() {
        return Ok(Terrain::None);
    }
    Terrain::from_name(name).ok_or_else(|| unknown_name("地形", name))
}
pub fn global_field(name: &str) -> PyResult<GlobalField> {
    GlobalField::from_name(name).ok_or_else(|| unknown_name("全体の場", name))
}
pub fn side_field(name: &str) -> PyResult<SideField> {
    SideField::from_name(name).ok_or_else(|| unknown_name("サイドの場", name))
}

/// jpoke の能力値キー: `"hp"/"atk"/"def"/"spa"/"spd"/"spe"/"accuracy"/"evasion"`
/// (jpoke `PokemonBuild.to_kwargs`/`modify_stats`)。別名 `H/A/B/C/D/S`・`acc`/`eva` も受け付ける。
pub fn stat(name: &str) -> PyResult<Stat> {
    let s = match name {
        "H" => Stat::Hp,
        "A" => Stat::Atk,
        "B" => Stat::Def,
        "C" => Stat::Spa,
        "D" => Stat::Spd,
        "S" => Stat::Spe,
        "acc" => Stat::Accuracy,
        "eva" => Stat::Evasion,
        _ => return Stat::from_name(name).ok_or_else(|| unknown_name("能力値", name)),
    };
    Ok(s)
}

/// jpoke `Command.name` ("MOVE_0", "SWITCH_2", "STRUGGLE" 等) → Command (`Command::from_name`)。
pub fn command(name: &str) -> PyResult<Command> {
    Command::from_name(name).ok_or_else(|| unknown_name("コマンド", name))
}
pub fn command_name(c: Command) -> String {
    c.name()
}

pub fn damage_roll(name: &str) -> PyResult<DamageRoll> {
    Ok(match name {
        "normal" => DamageRoll::Normal,
        "average" => DamageRoll::Average,
        "max" => DamageRoll::Max,
        "min" => DamageRoll::Min,
        _ => return Err(bad(format!("damage_roll: {name:?}"))),
    })
}

// ---------------------------------------------------------------- Python 値の小道具

/// None または str (`""` も None 相当として呼び出し側で扱う)。
fn opt_str(v: &Bound<'_, PyAny>, key: &str) -> PyResult<String> {
    if v.is_none() {
        return Ok(String::new());
    }
    v.extract::<String>()
        .map_err(|_| PyTypeError::new_err(format!("{key}: str が必要")))
}

/// Mapping の (key, value) を挿入順で。
pub fn mapping_items<'py>(
    obj: &Bound<'py, PyAny>,
) -> PyResult<Vec<(Bound<'py, PyAny>, Bound<'py, PyAny>)>> {
    if let Ok(d) = obj.cast::<PyDict>() {
        return Ok(d.iter().collect());
    }
    let items = obj
        .call_method0("items")
        .map_err(|_| PyTypeError::new_err("Mapping が必要"))?;
    let mut out = Vec::new();
    for it in items.try_iter()? {
        let it = it?;
        out.push((it.get_item(0)?, it.get_item(1)?));
    }
    Ok(out)
}

/// 文字列以外の Sequence を列挙 (str は拒否)。
pub fn sequence_items<'py>(obj: &Bound<'py, PyAny>, key: &str) -> PyResult<Vec<Bound<'py, PyAny>>> {
    if obj.is_instance_of::<PyString>() {
        return Err(PyTypeError::new_err(format!(
            "{key}: Sequence が必要 (str 不可)"
        )));
    }
    let mut out = Vec::new();
    for x in obj
        .try_iter()
        .map_err(|_| PyTypeError::new_err(format!("{key}: Sequence が必要")))?
    {
        out.push(x?);
    }
    Ok(out)
}

/// `{stat: int}` (部分上書き) または 6 要素リスト → `base` を更新した配列。
fn six_stats(v: &Bound<'_, PyAny>, key: &str, base: [u8; 6]) -> PyResult<[u8; 6]> {
    let mut out = base;
    let to_u8 = |x: &Bound<'_, PyAny>| -> PyResult<u8> {
        let i: i64 = x.extract()?;
        u8::try_from(i).map_err(|_| bad(format!("{key}: 0..255 の整数が必要 ({i})")))
    };
    if v.is_instance_of::<PyDict>() || v.hasattr("items")? {
        for (k, x) in mapping_items(v)? {
            let s = stat(&k.extract::<String>()?)?;
            if s.idx() >= 6 {
                return Err(bad(format!("{key}: {} は指定できない", s.name())));
            }
            out[s.idx()] = to_u8(&x)?;
        }
    } else {
        let xs = sequence_items(v, key)?;
        if xs.len() != 6 {
            return Err(bad(format!("{key}: 6 要素のリストか dict が必要")));
        }
        for (o, x) in out.iter_mut().zip(&xs) {
            *o = to_u8(x)?;
        }
    }
    Ok(out)
}

fn moves_list(v: &Bound<'_, PyAny>) -> PyResult<Vec<Move>> {
    let mut out = Vec::new();
    if v.is_none() {
        return Ok(out);
    }
    let xs = sequence_items(v, "moves")?;
    if xs.len() > 4 {
        return Err(bad(format!("moves: 技は 4 個まで ({} 個)", xs.len())));
    }
    for x in xs {
        out.push(move_id(&x.extract::<String>()?)?);
    }
    Ok(out)
}

// ---------------------------------------------------------------- ObservationEstimate

/// 属性 (jpoke / fast_jpoke の `ObservationEstimate`、任意のオブジェクト) または Mapping のキーを読む。無ければ None。
fn attr_or_key<'py>(obj: &Bound<'py, PyAny>, key: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
    let v = if let Ok(d) = obj.cast::<PyDict>() {
        d.get_item(key)?
    } else if obj.hasattr(key)? {
        Some(obj.getattr(key)?)
    } else if obj.hasattr("get")? && obj.hasattr("items")? {
        Some(obj.call_method1("get", (key,))?)
    } else {
        None
    };
    Ok(v.filter(|v| !v.is_none()))
}

/// jpoke `ObservationEstimate` 相当 (属性 nature / evs / item / ability / moves / selected を持つオブジェクト、
/// または同じキーの Mapping)。jpoke と同じく `""`・空 dict・空リストは未指定扱い。
/// evs: 6 要素リスト = 全置換、`{stat: 0..32}` = 指定分だけ (未指定は 0)。moves は何個でもよい (補うのは計 4 つまで)。
pub fn observation_estimate(obj: &Bound<'_, PyAny>) -> PyResult<ObservationEstimate> {
    let mut e = ObservationEstimate::default();
    let name = |k: &str| -> PyResult<String> {
        match attr_or_key(obj, k)? {
            Some(v) => opt_str(&v, k),
            None => Ok(String::new()),
        }
    };
    let n = name("nature")?;
    if !n.is_empty() {
        e.nature = Some(nature(&n)?);
    }
    let it = name("item")?;
    if !it.is_empty() {
        e.item = Some(item(&it)?);
    }
    let ab = name("ability")?;
    if !ab.is_empty() {
        e.ability = Some(ability(&ab)?);
    }
    if let Some(v) = attr_or_key(obj, "evs")? {
        if v.is_instance_of::<PyDict>() || v.hasattr("items")? {
            let mut p = [None; 6];
            for (k, x) in mapping_items(&v)? {
                let st = stat(&k.extract::<String>()?)?;
                if st.idx() >= 6 {
                    return Err(bad(format!("evs: {} は指定できない", st.name())));
                }
                let i: i64 = x.extract()?;
                p[st.idx()] = Some(
                    u8::try_from(i).map_err(|_| bad(format!("evs: 0..255 の整数が必要 ({i})")))?,
                );
            }
            e.evs = Some(EstimateEvs::Partial(p));
        } else {
            e.evs = Some(EstimateEvs::Full(six_stats(&v, "evs", [0; 6])?));
        }
    }
    if let Some(v) = attr_or_key(obj, "moves")? {
        for x in sequence_items(&v, "moves")? {
            e.moves.push(move_id(&x.extract::<String>()?)?);
        }
    }
    if let Some(v) = attr_or_key(obj, "selected")? {
        e.selected = v.is_truthy()?;
    }
    Ok(e)
}

/// `{相手 team の添字: 推定値}` (Mapping) → `(添字, ObservationEstimate)` の列 (挿入順)。None は空。
pub fn observation_estimates(
    obj: Option<&Bound<'_, PyAny>>,
) -> PyResult<Vec<(u8, ObservationEstimate)>> {
    let mut out = Vec::new();
    let Some(obj) = obj.filter(|o| !o.is_none()) else {
        return Ok(out);
    };
    for (k, v) in mapping_items(obj)? {
        let i: i64 = k
            .extract()
            .map_err(|_| PyTypeError::new_err("estimates: キーは相手 team の添字 (int)"))?;
        let i =
            u8::try_from(i).map_err(|_| bad(format!("相手 team の範囲外の index です: {i}")))?;
        out.push((i, observation_estimate(&v)?));
    }
    Ok(out)
}

// ---------------------------------------------------------------- TeamSpec

const BUILD_KEYS: [&str; 10] = [
    "name",
    "nature",
    "level",
    "ability",
    "item",
    "moves",
    "tera_type",
    "gender",
    "evs",
    "ivs",
];

/// 1 体の TeamSpec 要素 (`PokemonBuild.to_kwargs()` 形の Mapping: name, nature, level, ability, item, moves,
/// tera_type, gender, evs ({stat: 0..32} | [6]), ivs ({stat:int} | [6]))。未知のキーは ValueError
/// (jpoke `add_pokemon(**kw)` は TypeError)。
pub fn build_from_mapping(obj: &Bound<'_, PyAny>) -> PyResult<PokemonBuild> {
    let items = mapping_items(obj)?;
    let mut name = None;
    for (k, _) in &items {
        let k: String = k.extract()?;
        if !BUILD_KEYS.contains(&k.as_str()) {
            return Err(bad(format!("TeamSpec: 未知のキー {k:?}")));
        }
    }
    for (k, v) in &items {
        if k.extract::<String>()? == "name" {
            name = Some(species(&v.extract::<String>()?)?);
        }
    }
    let mut b = PokemonBuild::new(name.ok_or_else(|| bad("TeamSpec: name が必要"))?);
    for (k, v) in &items {
        match k.extract::<String>()?.as_str() {
            "nature" => b.nature = nature(&opt_str(v, "nature")?)?,
            "level" => {
                if !v.is_none() {
                    let l: i64 = v.extract()?;
                    b.level = u8::try_from(l)
                        .ok()
                        .filter(|l| (1..=100).contains(l))
                        .ok_or_else(|| bad(format!("level: 1..100 ({l})")))?;
                }
            }
            "ability" => b.ability = ability(&opt_str(v, "ability")?)?,
            "item" => b.item = item(&opt_str(v, "item")?)?,
            "moves" => b.moves = moves_list(v)?.into_iter().collect(),
            "tera_type" => {
                let t = opt_str(v, "tera_type")?;
                b.tera_type = if t.is_empty() {
                    None
                } else {
                    Some(type_id(&t)?)
                };
            }
            "gender" => {
                b.gender = match opt_str(v, "gender")?.as_str() {
                    "" => Gender::None,
                    "male" => Gender::Male,
                    "female" => Gender::Female,
                    g => return Err(bad(format!("gender: {g:?}"))),
                }
            }
            "evs" if !v.is_none() => b.evs = six_stats(v, "evs", b.evs)?,
            "ivs" if !v.is_none() => b.ivs = six_stats(v, "ivs", b.ivs)?,
            _ => {}
        }
    }
    Ok(b)
}

/// TeamSpec (Sequence[Mapping]) → 構築引数列 (1〜6 体)。
pub fn team_spec(obj: &Bound<'_, PyAny>) -> PyResult<Vec<PokemonBuild>> {
    let xs = sequence_items(obj, "team")?;
    if xs.is_empty() || xs.len() > 6 {
        return Err(bad(format!("team: 1〜6 体 ({} 体)", xs.len())));
    }
    xs.iter().map(build_from_mapping).collect()
}

/// jpoke `add_pokemon` と同手順 (構築 → evs 部分上書き → ivs, keep_absolute)。
/// keep_absolute は満タンを保つので `Pokemon::new` (evs/ivs 込みで計算 → hp=max_hp) と同値。
pub fn prepare_pokemon(b: &PokemonBuild) -> Pokemon {
    let mut mon = Pokemon::new(b);
    mon.set_evs(b.evs, HpPolicy::KeepAbsolute);
    mon.set_ivs(b.ivs, HpPolicy::KeepAbsolute);
    mon
}

/// BotPolicy の belief (`{mon 名: build kwargs}` = bot `fill_from_belief` の `by`) → Belief (挿入順保持)。
pub fn belief(obj: &Bound<'_, PyAny>) -> PyResult<Belief> {
    let mut by_name = Vec::new();
    for (k, v) in mapping_items(obj)? {
        let s = species(&k.extract::<String>()?)?;
        by_name.push((s, belief_build(&v)?));
    }
    Ok(Belief { by_name })
}

/// build kwargs 1 つ → BeliefBuild (name/level/tera_type/gender/ivs は無視: bot `fill_from_belief` が使わない)。
pub fn belief_build(obj: &Bound<'_, PyAny>) -> PyResult<BeliefBuild> {
    let mut b = BeliefBuild {
        moves: Default::default(),
        item: Item::None,
        ability: Ability::None,
        nature: Nature::Serious,
        evs: Default::default(),
    };
    for (k, v) in mapping_items(obj)? {
        match k.extract::<String>()?.as_str() {
            "moves" => b.moves = moves_list(&v)?.into_iter().collect(),
            "item" => b.item = item(&opt_str(&v, "item")?)?,
            "ability" => b.ability = ability(&opt_str(&v, "ability")?)?,
            "nature" => b.nature = nature(&opt_str(&v, "nature")?)?,
            "evs" if !v.is_none() => {
                if v.hasattr("items")? {
                    for (sk, sv) in mapping_items(&v)? {
                        let s = stat(&sk.extract::<String>()?)?;
                        let x: i64 = sv.extract()?;
                        let x = u8::try_from(x).map_err(|_| bad(format!("evs: {x}")))?;
                        if s.idx() >= 6 || b.evs.iter().any(|(t, _)| *t == s) {
                            return Err(bad(format!("evs: {} は指定できない", s.name())));
                        }
                        b.evs.push((s, x));
                    }
                } else {
                    let a = six_stats(&v, "evs", [0; 6])?;
                    for (i, x) in a.into_iter().enumerate() {
                        b.evs.push((Stat::ALL[i], x));
                    }
                }
            }
            _ => {}
        }
    }
    Ok(b)
}

// ---------------------------------------------------------------- JSON 値 → Python

/// fj-core の JSON 値 (`EventLog::to_j` 等) → Python オブジェクト。
pub fn j_to_py<'py>(py: Python<'py>, j: &J) -> PyResult<Bound<'py, PyAny>> {
    Ok(match j {
        J::Null => py.None().into_bound(py),
        J::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        J::Int(i) => i.into_pyobject(py)?.into_any(),
        J::Float(f) => f.into_pyobject(py)?.into_any(),
        J::Str(s) => PyString::new(py, s).into_any(),
        J::Arr(a) => {
            let l = PyList::empty(py);
            for x in a {
                l.append(j_to_py(py, x)?)?;
            }
            l.into_any()
        }
        J::Obj(kv) => {
            let d = PyDict::new(py);
            for (k, v) in kv {
                d.set_item(k, j_to_py(py, v)?)?;
            }
            d.into_any()
        }
    })
}

// ---------------------------------------------------------------- 差分テストの MonSpec (JSON)

fn name_of<T>(j: Option<&J>, key: &str, f: impl Fn(&str) -> Option<T>, default: T) -> PyResult<T> {
    match j {
        None | Some(J::Null) => Ok(default),
        Some(J::Str(s)) => f(s).ok_or_else(|| bad(format!("{key}: 不明な名前 {s:?}"))),
        Some(v) => Err(bad(format!("{key}: 文字列でない {v:?}"))),
    }
}

fn six_json(j: &J, key: &str) -> PyResult<[u8; 6]> {
    let a = j
        .as_arr()
        .filter(|a| a.len() == 6)
        .ok_or_else(|| bad(format!("{key}: 6 要素のリストが必要")))?;
    let mut out = [0u8; 6];
    for (o, v) in out.iter_mut().zip(a) {
        *o = v
            .as_i64()
            .and_then(|x| u8::try_from(x).ok())
            .ok_or_else(|| bad(format!("{key}: 整数が必要")))?;
    }
    Ok(out)
}

/// MonSpec → Pokemon (jpoke `build_pokemon`: 構築 → set_evs → set_ivs, いずれも keep_absolute)。
pub fn mon_from_json(spec: &J) -> PyResult<Pokemon> {
    let species = name_of(
        spec.get("name"),
        "name",
        |s| Species::from_name(s).map(Some),
        None,
    )?
    .ok_or_else(|| bad("MonSpec.name が必要"))?;
    let mut b = PokemonBuild::new(species);
    b.gender = match spec.get("gender").and_then(J::as_str).unwrap_or("") {
        "" => Gender::None,
        "male" => Gender::Male,
        "female" => Gender::Female,
        g => return Err(bad(format!("gender: {g:?}"))),
    };
    b.nature = name_of(spec.get("nature"), "nature", Nature::from_name, b.nature)?;
    if let Some(l) = spec.get("level").and_then(J::as_i64) {
        b.level = u8::try_from(l).map_err(|_| bad("level"))?;
    }
    b.ability = name_of(
        spec.get("ability"),
        "ability",
        Ability::from_name,
        Ability::None,
    )?;
    b.item = name_of(spec.get("item"), "item", Item::from_name, Item::None)?;
    if let Some(ms) = spec.get("moves").filter(|m| !m.is_null()) {
        let ms = ms.as_arr().ok_or_else(|| bad("moves: リストが必要"))?;
        if ms.len() > 4 {
            return Err(bad("moves: 5 個以上"));
        }
        let mut v = Vec::new();
        for m in ms {
            let id = name_of(Some(m), "moves", |s| Move::from_name(s).map(Some), None)?;
            v.push(id.ok_or_else(|| bad("moves: 空"))?);
        }
        b.moves = v.into_iter().collect();
    }
    b.tera_type = match spec.get("tera_type") {
        None | Some(J::Null) => None,
        t => Some(name_of(t, "tera_type", Type::from_name, Type::None)?),
    };
    let mut mon = Pokemon::new(&b);
    if let Some(e) = spec.get("evs") {
        mon.set_evs(six_json(e, "evs")?, HpPolicy::KeepAbsolute);
    }
    if let Some(i) = spec.get("ivs") {
        mon.set_ivs(six_json(i, "ivs")?, HpPolicy::KeepAbsolute);
    }
    Ok(mon)
}

/// シナリオの options (JSON) → BattleOption (`n_selected` は呼び出し側で読む)。
pub fn option_from_json(o: Option<&J>) -> PyResult<BattleOption> {
    let mut opt = BattleOption::default();
    let Some(o) = o.filter(|o| !o.is_null()) else {
        return Ok(opt);
    };
    let J::Obj(kv) = o else {
        return Err(bad("options: dict が必要"));
    };
    for (k, v) in kv {
        let b = || v.as_bool().ok_or_else(|| bad(format!("options.{k}: bool")));
        match k.as_str() {
            "n_selected" => {}
            "mega_evolution" => opt.mega_evolution = b()?,
            "terastal" => opt.terastal = b()?,
            "double_battle" => opt.double_battle = b()?,
            "open_sheet" => opt.open_sheet = b()?,
            "critical_mode" => {
                opt.critical_mode = match v.as_str() {
                    Some("normal") => CriticalMode::Normal,
                    Some("always") => CriticalMode::Always,
                    _ => return Err(bad(format!("options.critical_mode: {v:?}"))),
                }
            }
            "damage_roll" => {
                opt.damage_roll = match v.as_str() {
                    Some("normal") => DamageRoll::Normal,
                    Some("average") => DamageRoll::Average,
                    Some("max") => DamageRoll::Max,
                    Some("min") => DamageRoll::Min,
                    _ => return Err(bad(format!("options.damage_roll: {v:?}"))),
                }
            }
            "accuracy_fix_threshold" => {
                opt.accuracy_fix_threshold = v.as_i64().map(|x| x as i32);
            }
            "effect_chance_threshold" => opt.effect_chance_threshold = v.as_f64(),
            _ => return Err(bad(format!("options: 未対応のキー {k:?}"))),
        }
    }
    Ok(opt)
}
