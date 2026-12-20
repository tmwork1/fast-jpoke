//! fj-data の全テーブルを jpoke の表現 (日本語キー・文字列) で JSON に書き出す。
//! `cargo run -p fj-data --example dump > out.json` → tests/test_fj_data.py が jpoke.data と比較する。

use fj_data::stats::*;
use fj_data::*;
use std::fmt::Write as _;
use std::io::Write as _;

fn js(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => write!(o, "\\u{:04x}", c as u32).unwrap(),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn arr<I: IntoIterator<Item = String>>(it: I) -> String {
    format!("[{}]", it.into_iter().collect::<Vec<_>>().join(","))
}

fn obj<I: IntoIterator<Item = (String, String)>>(it: I) -> String {
    let v: Vec<String> = it
        .into_iter()
        .map(|(k, v)| format!("{}:{}", js(&k), v))
        .collect();
    format!("{{{}}}", v.join(","))
}

fn f(x: f64) -> String {
    format!("{x:?}")
}

fn opt<T: ToString>(x: Option<T>) -> String {
    x.map_or("null".into(), |v| v.to_string())
}

fn regs(bits: u8) -> String {
    arr(Regulation::ALL
        .iter()
        .filter(|r| bits & r.bit() != 0)
        .map(|r| js(r.name())))
}

fn handlers(hs: &[HandlerDecl]) -> String {
    arr(hs.iter().map(|h| {
        let (ev, kind) = match h.event {
            EventKind::Event(e) => (e.name(), "Event"),
            EventKind::Domain(e) => (e.name(), "DomainEvent"),
        };
        let arg = match h.arg {
            HandlerArg::None => "null".to_string(),
            HandlerArg::Volatile(v) => js(v.name()),
        };
        let source = match h.source {
            HandlerSource::Ability => "ability",
            HandlerSource::Item => "item",
            HandlerSource::Move => "move",
            HandlerSource::Ailment => "ailment",
            HandlerSource::Volatile => "volatile",
            HandlerSource::Field => "field",
        };
        let role = match h.role {
            Role::Source => "source",
            Role::Target => "target",
            Role::Attacker => "attacker",
            Role::Defender => "defender",
        };
        let side = match h.side {
            Side::SelfSide => "self",
            Side::Foe => "foe",
        };
        arr([
            js(kind),
            js(ev),
            js(h.func.name()),
            arg,
            js(source),
            js(&format!("{role}:{side}")),
            h.priority.to_string(),
            h.once.to_string(),
            h.skip_subject_check.to_string(),
            h.allow_fainted_subject.to_string(),
            arr(h.ignored_disable_reasons.iter().map(|r| js(r.name()))),
        ])
    }))
}

fn lethal(hs: &[LethalHandlerDecl]) -> String {
    arr(hs.iter().map(|h| {
        let subj = match h.subject {
            None => "null".to_string(),
            Some(LethalSubject::Attacker) => js("attacker"),
            Some(LethalSubject::Defender) => js("defender"),
        };
        arr([
            js(h.event.name()),
            js(h.func.name()),
            subj,
            h.priority.to_string(),
        ])
    }))
}

fn species() -> String {
    obj(Species::ALL.iter().map(|&s| {
        let d = s.data();
        let v = obj([
            ("showdown_id".into(), js(d.showdown_id)),
            ("showdown_name".into(), js(d.showdown_name)),
            ("num".into(), d.num.to_string()),
            ("forme".into(), js(d.forme)),
            ("base_forme".into(), js(d.base_forme)),
            ("types".into(), arr(d.types.iter().map(|t| js(t.name())))),
            (
                "abilities".into(),
                arr(d.abilities.iter().map(|a| js(a.name()))),
            ),
            ("base".into(), arr(d.base.iter().map(|x| x.to_string()))),
            ("weight".into(), f(d.weight)),
            ("height".into(), f(d.height)),
            (
                "pre_evolution".into(),
                js(d.pre_evolution.map_or("", |p| p.name())),
            ),
            ("evos".into(), arr(d.evos.iter().map(|e| js(e.name())))),
            (
                "gender_ratio".into(),
                arr([f(d.gender_ratio.0), f(d.gender_ratio.1)]),
            ),
            ("required_item".into(), js(d.required_item)),
            ("regulations".into(), regs(d.regulations)),
            (
                "banned_moves".into(),
                obj(d
                    .banned_moves
                    .iter()
                    .map(|(r, ms)| (r.name().to_string(), arr(ms.iter().map(|m| js(m.name())))))),
            ),
            (
                "mega_base".into(),
                d.mega_base
                    .map_or("null".into(), |(b, i)| arr([js(b.name()), js(i.name())])),
            ),
            (
                "megas".into(),
                obj(d
                    .megas
                    .iter()
                    .map(|(i, m)| (i.name().to_string(), js(m.name())))),
            ),
            (
                "learnset_raw".into(),
                arr(d.learnset_raw().map(|m| js(m.name()))),
            ),
            ("learnset".into(), arr(d.learnset().map(|m| js(m.name())))),
        ]);
        (s.name().to_string(), v)
    }))
}

fn moves() -> String {
    obj(Move::ALL.iter().map(|&m| {
        let d = m.data();
        let cat = match d.category {
            MoveCategory::Physical => "physical",
            MoveCategory::Special => "special",
            MoveCategory::Status => "status",
        };
        let tgt = match d.target {
            MoveTarget::Foe => "foe",
            MoveTarget::FoeSide => "foe_side",
            MoveTarget::OwnSide => "own_side",
            MoveTarget::SelfTarget => "self",
            MoveTarget::Field => "field",
        };
        let mh = d.multi_hit.map_or("null".into(), |h| {
            obj([
                ("min".into(), h.min.to_string()),
                ("max".into(), h.max.to_string()),
                (
                    "check_hit_each_time".into(),
                    h.check_hit_each_time.to_string(),
                ),
                (
                    "power_sequence".into(),
                    arr(h.power_sequence.iter().map(|x| x.to_string())),
                ),
            ])
        });
        let v = obj([
            ("type".into(), js(d.type_.name())),
            ("category".into(), js(cat)),
            ("pp".into(), d.pp.to_string()),
            ("power".into(), opt(d.power)),
            ("accuracy".into(), opt(d.accuracy)),
            ("priority".into(), d.priority.to_string()),
            ("crit_ratio".into(), d.crit_ratio.to_string()),
            ("target".into(), js(tgt)),
            ("multi_hit".into(), mh),
            (
                "flags".into(),
                arr(MoveFlag::ALL
                    .iter()
                    .filter(|x| d.has_flag(**x))
                    .map(|x| js(x.name()))),
            ),
            ("exist".into(), d.exist.to_string()),
            ("handlers".into(), handlers(d.handlers)),
            ("lethal_handlers".into(), lethal(d.lethal_handlers)),
        ]);
        (m.name().to_string(), v)
    }))
}

fn abilities() -> String {
    obj(Ability::ALL.iter().map(|&a| {
        let d = a.data();
        let v = obj([
            ("implemented".into(), d.implemented.to_string()),
            (
                "flags".into(),
                arr(AbilityFlag::ALL
                    .iter()
                    .filter(|x| d.has_flag(**x))
                    .map(|x| js(x.name()))),
            ),
            ("handlers".into(), handlers(d.handlers)),
            ("lethal_handlers".into(), lethal(d.lethal_handlers)),
        ]);
        (a.name().to_string(), v)
    }))
}

fn type_mods(xs: &[(Type, f64)]) -> String {
    obj(xs.iter().map(|(t, x)| (t.name().to_string(), f(*x))))
}

fn items() -> String {
    obj(Item::ALL.iter().map(|&i| {
        let d = i.data();
        let me = if d.mega_evolve.is_empty() {
            "null".into()
        } else {
            obj(d
                .mega_evolve
                .iter()
                .map(|(a, b)| (a.name().to_string(), js(b.name()))))
        };
        let v = obj([
            ("removable".into(), d.removable.to_string()),
            ("fling_power".into(), d.fling_power.to_string()),
            ("no_fling".into(), d.no_fling.to_string()),
            (
                "power_modifier_by_type".into(),
                type_mods(d.power_modifier_by_type),
            ),
            (
                "damage_modifier_by_type".into(),
                type_mods(d.damage_modifier_by_type),
            ),
            ("mega_evolve".into(), me),
            ("regulations".into(), regs(d.regulations)),
            ("handlers".into(), handlers(d.handlers)),
            ("lethal_handlers".into(), lethal(d.lethal_handlers)),
        ]);
        (i.name().to_string(), v)
    }))
}

fn effects() -> String {
    let fields = obj(Field::ALL.iter().map(|&x| {
        let d = x.data();
        let kind = match x.kind() {
            FieldKind::None => "none",
            FieldKind::Weather => "weather",
            FieldKind::Terrain => "terrain",
            FieldKind::Global => "global",
            FieldKind::Side => "side",
        };
        (
            x.name().to_string(),
            obj([
                ("kind".into(), js(kind)),
                ("max_count".into(), d.max_count.to_string()),
                ("handlers".into(), handlers(d.handlers)),
                ("lethal_handlers".into(), lethal(d.lethal_handlers)),
            ]),
        )
    }));
    let ailments = obj(Ailment::ALL.iter().map(|&x| {
        let d = x.data();
        (
            x.name().to_string(),
            obj([
                ("is_sleep".into(), d.is_sleep.to_string()),
                ("uncurable".into(), d.uncurable.to_string()),
                ("handlers".into(), handlers(d.handlers)),
                ("lethal_handlers".into(), lethal(d.lethal_handlers)),
            ]),
        )
    }));
    let volatiles = obj(Volatile::ALL.iter().map(|&x| {
        let d = x.data();
        (
            x.name().to_string(),
            obj([
                ("forced".into(), d.forced.to_string()),
                ("handlers".into(), handlers(d.handlers)),
                ("lethal_handlers".into(), lethal(d.lethal_handlers)),
            ]),
        )
    }));
    let wp = obj(Weather::ALL
        .iter()
        .map(|w| (w.name().to_string(), w.priority().to_string())));
    let groups = obj([
        (
            "weather".into(),
            arr(Weather::ALL.iter().map(|x| js(x.field().name()))),
        ),
        (
            "terrain".into(),
            arr(Terrain::ALL.iter().map(|x| js(x.field().name()))),
        ),
        (
            "global".into(),
            arr(GlobalField::ALL.iter().map(|x| js(x.field().name()))),
        ),
        (
            "side".into(),
            arr(SideField::ALL.iter().map(|x| js(x.field().name()))),
        ),
    ]);
    obj([
        ("fields".into(), fields),
        ("ailments".into(), ailments),
        ("volatiles".into(), volatiles),
        ("weather_priority".into(), wp),
        ("field_groups".into(), groups),
    ])
}

/// 実数値計算のグリッド: [level, base, iv, ev_chmp, nc, hp, stat]。
fn stats_grid() -> String {
    let mut rows = Vec::new();
    for level in [1u32, 50, 100] {
        for base in 1u32..=255 {
            for iv in [0u32, 31] {
                for ev in [0u32, 1, 32] {
                    for nc in [0.9f64, 1.0, 1.1] {
                        let e = chmp_to_legacy_effort(ev);
                        rows.push(format!(
                            "[{level},{base},{iv},{ev},{},{},{}]",
                            f(nc),
                            calc_hp(level, base, iv, e),
                            calc_stat(level, base, iv, e, nc)
                        ));
                    }
                }
            }
        }
    }
    format!("[{}]", rows.join(","))
}

fn main() {
    let tables = obj([
        ("types".into(), arr(Type::ALL.iter().map(|t| js(t.name())))),
        (
            "type_chart".into(),
            arr(TYPE_CHART.iter().map(|row| arr(row.iter().map(|x| f(*x))))),
        ),
        (
            "natures".into(),
            obj(Nature::ALL.iter().map(|n| {
                (
                    n.name().to_string(),
                    arr(n.modifier().iter().map(|x| f(*x))),
                )
            })),
        ),
        (
            "mega_stones".into(),
            obj(MEGA_STONES.iter().map(|(s, fs)| {
                (
                    s.name().to_string(),
                    obj(fs.iter().map(|(a, b)| (a.name().to_string(), js(b.name())))),
                )
            })),
        ),
        (
            "plate_to_type".into(),
            obj(PLATE_TO_TYPE
                .iter()
                .map(|(i, t)| (i.name().to_string(), js(t.name())))),
        ),
        (
            "memory_to_type".into(),
            obj(MEMORY_TO_TYPE
                .iter()
                .map(|(i, t)| (i.name().to_string(), js(t.name())))),
        ),
        (
            "events".into(),
            arr(Event::ALL.iter().map(|e| js(e.name()))),
        ),
        (
            "domain_events".into(),
            arr(DomainEvent::ALL.iter().map(|e| js(e.name()))),
        ),
        (
            "lethal_events".into(),
            arr(LethalEvent::ALL.iter().map(|e| js(e.name()))),
        ),
        ("species".into(), species()),
        ("moves".into(), moves()),
        ("abilities".into(), abilities()),
        ("items".into(), items()),
        ("effects".into(), effects()),
        ("stats_grid".into(), stats_grid()),
    ]);
    let mut out = std::io::stdout().lock();
    out.write_all(tables.as_bytes()).unwrap();
    out.write_all(b"\n").unwrap();
}
