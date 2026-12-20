//! `fast_jpoke._native.data` と mega API (PHASE4_5 §3.2)。所有: S5-PY。GIL 保持のまま (軽量)。
//!
//! dict はすべて jpoke の dict 順 (POKEDEX 順・MEGA_STONES 順) で返す。

use fj_core::fj_data::{
    mega, type_effectiveness as type_eff, Ability, Item, MoveCategory, Nature, Species, Type,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use crate::convert;

/// bot `strip_form` / `resolve_species` の `re.sub(r"\(.*\)$", "", name)`。
fn strip_form(name: &str) -> &str {
    match name.find('(') {
        Some(i) if name.ends_with(')') => &name[..i],
        _ => name,
    }
}

/// bot `resolve_species` と同規則 (完全一致 → 括弧除去 → base+"(" 前方一致の最初 (POKEDEX 順) → そのまま)。
#[pyfunction]
pub fn resolve_species(name: &str) -> String {
    if Species::from_name(name).is_some() {
        return name.to_string();
    }
    let base = strip_form(name);
    if Species::from_name(base).is_some() {
        return base.to_string();
    }
    let prefix = format!("{base}(");
    Species::ALL
        .iter()
        .map(|s| s.name())
        .find(|n| n.starts_with(&prefix))
        .unwrap_or(name)
        .to_string()
}

fn names<'py, T: Copy>(
    py: Python<'py>,
    xs: impl IntoIterator<Item = T>,
    f: impl Fn(T) -> &'static str,
) -> PyResult<Bound<'py, PyList>> {
    PyList::new(py, xs.into_iter().map(f))
}

/// `{"types": [...], "base": [6], "abilities": [...], "weight": float, "height", "num"}`。
#[pyfunction]
pub fn species(py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
    let d = convert::species(name)?.data();
    let out = PyDict::new(py);
    out.set_item("types", names(py, d.types.iter().copied(), Type::name)?)?;
    out.set_item("base", PyList::new(py, d.base)?)?;
    out.set_item(
        "abilities",
        names(py, d.abilities.iter().copied(), Ability::name)?,
    )?;
    out.set_item("weight", d.weight)?;
    out.set_item("height", d.height)?;
    out.set_item("num", d.num)?;
    Ok(out.into_any().unbind())
}

fn category_name(c: MoveCategory) -> &'static str {
    match c {
        MoveCategory::Physical => "physical",
        MoveCategory::Special => "special",
        MoveCategory::Status => "status",
    }
}

/// `{"type","category","power"(None 可),"accuracy"(None 可),"pp","priority"}`。
#[pyfunction(name = "move")]
pub fn move_(py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
    let d = convert::move_id(name)?.data();
    let out = PyDict::new(py);
    out.set_item("type", d.type_.name())?;
    out.set_item("category", category_name(d.category))?;
    out.set_item("power", d.power)?;
    out.set_item("accuracy", d.accuracy)?;
    out.set_item("pp", d.pp)?;
    out.set_item("priority", d.priority)?;
    Ok(out.into_any().unbind())
}

/// `{"removable", "fling_power", "mega_evolve": {base: mega}}`。
#[pyfunction]
pub fn item(py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
    let d = convert::item(name)?.data();
    let out = PyDict::new(py);
    out.set_item("removable", d.removable)?;
    out.set_item("fling_power", d.fling_power)?;
    let m = PyDict::new(py);
    for (b, s) in d.mega_evolve {
        m.set_item(b.name(), s.name())?;
    }
    out.set_item("mega_evolve", m)?;
    Ok(out.into_any().unbind())
}

/// `{"implemented": bool}`。
#[pyfunction]
pub fn ability(py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
    let d = convert::ability(name)?.data();
    let out = PyDict::new(py);
    out.set_item("implemented", d.implemented)?;
    Ok(out.into_any().unbind())
}

/// jpoke `NATURE_MODIFIER[name]` ([H, A, B, C, D, S] の補正)。
#[pyfunction]
pub fn nature(name: &str) -> PyResult<Vec<f64>> {
    Ok(convert::nature(name)?.modifier().to_vec())
}

/// jpoke `get_type_effectiveness` と同値。
#[pyfunction]
pub fn type_effectiveness(atk: &str, defs: Vec<String>) -> PyResult<f64> {
    // jpoke の TYPES は "" (タイプなし) を含み、相性は 1.0。
    let tid = |n: &str| {
        if n.is_empty() {
            Ok(Type::None)
        } else {
            convert::type_id(n)
        }
    };
    let a = tid(atk)?;
    let ds = defs.iter().map(|d| tid(d)).collect::<PyResult<Vec<_>>>()?;
    Ok(type_eff(a, &ds))
}

/// `{atk: {def: 倍率}}` (jpoke `TYPE_MODIFIER` を全タイプで埋めたもの)。
#[pyfunction]
pub fn type_chart(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let out = PyDict::new(py);
    let types = || Type::ALL.into_iter().filter(|t| *t != Type::None);
    for a in types() {
        let row = PyDict::new(py);
        for d in types() {
            row.set_item(d.name(), a.effectiveness_against(d))?;
        }
        out.set_item(a.name(), row)?;
    }
    Ok(out.into_any().unbind())
}

/// kind の全名前 (jpoke の dict 順)。kind: "species"|"move"|"item"|"ability"|"nature"|"type"。
#[pyfunction]
pub fn all_names(kind: &str) -> PyResult<Vec<&'static str>> {
    let v: Vec<&'static str> = match kind {
        "species" => Species::ALL.iter().map(|x| x.name()).collect(),
        "move" => fj_core::fj_data::Move::ALL
            .iter()
            .map(|x| x.name())
            .collect(),
        "item" => Item::ALL
            .iter()
            .filter(|x| **x != Item::None)
            .map(|x| x.name())
            .collect(),
        "ability" => Ability::ALL
            .iter()
            .filter(|x| **x != Ability::None)
            .map(|x| x.name())
            .collect(),
        "nature" => Nature::ALL.iter().map(|x| x.name()).collect(),
        "type" => Type::ALL
            .iter()
            .filter(|x| **x != Type::None)
            .map(|x| x.name())
            .collect(),
        _ => return Err(PyValueError::new_err(format!("kind: {kind:?}"))),
    };
    Ok(v)
}

/// kind: "species"|"move"|"item"|"ability"|"nature"|"type"。`""` は偽。
#[pyfunction]
pub fn is_known(kind: &str, name: &str) -> PyResult<bool> {
    if name.is_empty() {
        return match kind {
            // jpoke の ITEMS / ABILITIES / TYPES は "" (なし) をキーに持つ。
            "item" | "ability" | "type" => Ok(true),
            "species" | "move" | "nature" => Ok(false),
            _ => Err(PyValueError::new_err(format!("kind: {kind:?}"))),
        };
    }
    Ok(match kind {
        "species" => Species::from_name(name).is_some(),
        "move" => fj_core::fj_data::Move::from_name(name).is_some(),
        "item" => Item::from_name(name).is_some(),
        "ability" => Ability::from_name(name).is_some(),
        "nature" => Nature::from_name(name).is_some(),
        "type" => Type::from_name(name).is_some(),
        _ => return Err(PyValueError::new_err(format!("kind: {kind:?}"))),
    })
}

/// jpoke `MEGA_STONES` 互換 `{stone: {base: mega}}` (同順)。
#[pyfunction]
pub fn mega_stones(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let out = PyDict::new(py);
    for (stone, forms) in mega::all_mega_stones() {
        let d = PyDict::new(py);
        for (b, m) in forms.iter() {
            d.set_item(b.name(), m.name())?;
        }
        out.set_item(stone.name(), d)?;
    }
    Ok(out.into_any().unbind())
}

/// jpoke `get_mega_base` と同値 (`(base, stone)` または None)。
#[pyfunction]
pub fn get_mega_base(mega_name: &str) -> Option<(&'static str, &'static str)> {
    let s = Species::from_name(mega_name)?;
    mega::mega_base(s).map(|(b, i)| (b.name(), i.name()))
}

/// jpoke `get_mega_forms` と同値 (`{stone: mega}`、毎回新しい dict)。`loose=True`: 括弧なし名で未登録なら
/// `strip_form(base)==name` の全フォルムの和 (POKEDEX 順に dict.update。同じストーンは後勝ち)。
#[pyfunction]
#[pyo3(signature = (name, *, loose = false))]
pub fn get_mega_forms(py: Python<'_>, name: &str, loose: bool) -> PyResult<Py<PyAny>> {
    let out = PyDict::new(py);
    let forms = Species::from_name(name).map_or(&[][..], mega::mega_forms);
    for (stone, m) in forms {
        out.set_item(stone.name(), m.name())?;
    }
    if loose && forms.is_empty() && !name.contains('(') {
        for s in Species::ALL {
            if strip_form(s.name()) == name {
                for (stone, m) in mega::mega_forms(s) {
                    out.set_item(stone.name(), m.name())?;
                }
            }
        }
    }
    Ok(out.into_any().unbind())
}

/// `fast_jpoke._native.data` サブモジュールと top-level の mega API を登録する。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let sub = PyModule::new(py, "data")?;
    sub.add_function(wrap_pyfunction!(resolve_species, &sub)?)?;
    sub.add_function(wrap_pyfunction!(species, &sub)?)?;
    sub.add_function(wrap_pyfunction!(move_, &sub)?)?;
    sub.add_function(wrap_pyfunction!(item, &sub)?)?;
    sub.add_function(wrap_pyfunction!(ability, &sub)?)?;
    sub.add_function(wrap_pyfunction!(nature, &sub)?)?;
    sub.add_function(wrap_pyfunction!(type_effectiveness, &sub)?)?;
    sub.add_function(wrap_pyfunction!(type_chart, &sub)?)?;
    sub.add_function(wrap_pyfunction!(all_names, &sub)?)?;
    sub.add_function(wrap_pyfunction!(is_known, &sub)?)?;
    sub.add_function(wrap_pyfunction!(mega_stones, &sub)?)?;
    sub.add_function(wrap_pyfunction!(get_mega_base, &sub)?)?;
    sub.add_function(wrap_pyfunction!(get_mega_forms, &sub)?)?;
    m.add_submodule(&sub)?;
    // `import fast_jpoke._native.data` を可能にする。
    py.import("sys")?
        .getattr("modules")?
        .set_item("fast_jpoke._native.data", &sub)?;
    m.add_function(wrap_pyfunction!(get_mega_base, m)?)?;
    m.add_function(wrap_pyfunction!(get_mega_forms, m)?)?;
    Ok(())
}
