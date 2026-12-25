# Phase 4/5 設計: ネイティブ探索・並列 sim_eval・PyO3 API・bot アダプタ

DESIGN §9 の詳細版 (実装者向け契約)。§9 と食い違う所は本書が正 (§9 は本書確定後に要約へ差し替える)。
参照 `path:line` は jpoke = `jpoke/src/jpoke/`、bot = `<app>/src/<app>/` 起点。

## 0. 前提 (2026-12-20 調査時点)

- jpoke: `main`、作業ツリーに `M .gitignore uv.lock`, `?? .internal/pokellmon/` (触らない)。
- 利用側アプリ: `master` @ `d5589d2`。未コミット: `captures/keep/*.png`, `config/algo.json`, `docs/journal.md`,
  `party/update_policy.py`、`?? .claude/worktrees/`。**`decision.py` / `party/sim_eval.py` はクリーン**。
  bot の venv は CPython **3.11.9** (Microsoft Store 版。abi3 wheel の import は可、ビルドは不可)、jpoke は editable 依存。
- fast-jpoke: `fj-search` は空、`fj-py` は `version` と差分ランナーのみ、`engine/observe.rs::build_observation` は `todo!`。
  Phase 3 (ハンドラ) は統合中。素の対戦 1.42 µs/step (PROGRESS P2 性能節)。

## 1. 再現対象の厳密な挙動

### 1.1 jpoke 探索の意味論 (`players/tree_search_player.py`, `minimax_player.py`)

用語: `me` = 探索する席、`op` = 1-me。`b` は観測盤面 (または探索 sim)。浮動小数は Python と同順の f64。
`py_min(a, s)` = `if s < a { s } else { a }` (Python `min(worst, score)`、NaN 安全性も同一)。

```text
evaluate_commands(obs):                               # tree_search_player.py:446-475
  (my, opp) = toplevel_commands(obs)
  if opp.is_empty(): return {}                        # my が空のときも結果は空 (score_commands が何も入れない)
  return score_commands(obs, my, opp, max_plies, respect_node_limit=false)   # max_nodes は無効化

toplevel_commands(b):                                 # :363-396
  my  = b.available_commands(me)                      # ← 推定より「前」に計算 (ON_MODIFY_COMMAND_OPTIONS 発火)
  opp = b.available_commands(op).clone()              # 観測なら last_available (snapshot) のコピー
  if has_estimate:                                    # BotPolicyPlayer は belief があれば真。_ProbePlayer は偽
      estimate(b)                                     # = fill_from_belief(b, op, by) (§1.4.6)
      for c in resolve_estimated(b, op): if c ∉ opp: opp.push(c)
  (filter_commands は恒等。bot は上書きしていない)

resolve_estimated(b, s):                              # :424-444
  req = b.states[s].required_command_type
  if req == Switch: return b.available_switch_commands(s, force=false)
  cs = b.available_action_commands(s); if req ∉ {None, Any}: cs.retain(is_type(req)); return cs

score_commands(b, my, opp, plies, respect):           # :300-329
  for m in my: { if respect && node_limit_reached()?: break; scores.push((m, score_command(b, m, opp, plies)?)) }

node_limit_reached():                                 # :360 + _ProbePlayer 上書き decision.py:130-135
  if deadline.is_some() && now > deadline: Err(Abort) # 深さごと破棄 (Python は _DeadlineExceeded 例外)
  max_nodes.map_or(false, |n| nodes >= n)

score_command(b, m, opp, plies):                      # minimax_player.py:19-50 / decision.py:150-165
  if w >= 1.0 (minimax):
     worst = +inf
     for o in opp: { if node_limit_reached()?: break
                     sim = b.branch()                 # = copy(reseed=True, copy_logs=False)。b.reseed_count += 1
                     configure(sim)                   # opt.damage_roll=Average, opt.accuracy_fix_threshold=Some(1)
                     sim.step(me→m, op→o); nodes += 1
                     worst = py_min(worst, evaluate_node(sim, plies)?) }
     return worst
  else (blend):  vals = 同じループで push; return blend(vals, w, win_value)   # §1.4.4

evaluate_node(sim, plies):                            # :398-404
  if sim.judge_winner().is_some() || plies <= 1: return evaluate(sim)
  return best_command(sim, plies-1)?.score

best_command(b, plies):                               # :234-298
  if plies == max_plies:                              # 入れ子探索 (§1.2.3) でのみ到達
     (my, opp) = toplevel_commands(b); if my.empty || opp.empty: return (fallback(b), NaN)
  else:
     old = b.phase; b.phase = Action
     my = b.available_commands(me); opp = b.available_commands(op)       # この順
     b.states[me].required = Any; b.states[op].required = Any; b.phase = old
     if my.empty || opp.empty: return (Struggle, evaluate(b))
  scores = score_commands(b, my, opp, plies, respect=true)?
  best = (my[0], -inf); for (c, s) in scores: if s > best.1: best = (c, s)    # 同点は先勝ち
  return best

evaluate(b):                                          # :83-97 + _ProbePlayer.evaluate decision.py:140-148
  w = b.judge_winner()                                # 副作用: TOD 決着なら winner 設定 (fj judge_winner と同じ)
  if w == me: return +inf; if w == op: return -inf
  v = total(me) - total(op)                           # total(s) = Σ_{team 全員 (選出外含む), hp>0} hp as f64 / max_hp as f64 (team 順、0 から逐次加算)
  if (boost_w != 0 || status_w != 0) && v.is_finite(): v += eval_extras(b)   # §1.4.5
  return v

fallback(b) = b.available_commands(me) から b.decision_rng.choice    # :99-106
```

- **分岐の乱数**: `branch` は親の `reseed_count` を 1 進め、子は `seed = reseed(parent.seed, parent.reseed_count)`
  (`core/battle.py:503-545`, fj `Battle::branch` 実装済み)。BranchCopier は `copy` と同一系列 (`core/battle.py:547-573`)。
  走査順は「自分の手 (外) × 相手の手 (内)」の深さ優先。**反復深化は同じ観測盤面 `obs` に対して depth=1,2,… と
  evaluate_commands を繰り返す**ので、depth=2 の子 seed は depth=1 が消費した分岐数の続きになる。
- `sim.step` は `step({self: m, opponent: o})`。予約は席ごとのリストなので順序は無関係。検証失敗は InvalidCommandError。
- 探索 sim 内の割り込み交代は `sim.policies` で解決 (§1.2.3 / §1.3)。相手席は観測の stub = `FirstLegal`。

### 1.2 decision (`decision.py`) — 対戦中の 1 手

#### 1.2.1 `_probe` (`:357-401`)
1. Python 前処理 (残す): 選出 `sel`、相手想定選出 `_opponent_lineup`、`n_sel` 絞り込み、`_own_kwargs` / `_opponent_kwargs`
   (メガ済みなら `_mega_name` = `MEGA_STONES[item][species]`)。
2. `Battle(me, opp, seed=0, terastal=False, mega_evolution=True, open_sheet=True, n_selected=n_sel)` →
   `start()` (選出 me=`sel`, opp=`range(n_sel)`)。**start の登場時効果 (いかく等) は同期より前に発動**。
3. 同期 (本物の盤面、イベント発火あり): 自分の `sel` 各個体に `_sync_mon` (hp 直接代入 `clamp(0,max_hp)`、hp>0 なら
   `set_ailment` → active のみ `modify_stats(非0のみ)`)、PP 直接代入 `clamp(0, data.pp)`。相手 lineup 各個体:
   hp = `0 if ratio<=0 else max(1, round(max_hp*min(1,ratio)))` (Python round=偶数丸め) → `_sync_mon`。
   場: weather → terrain → own side → opp side → global の順 (各要素の失敗は握りつぶす)。
4. `risks_out` 指定時 `_switch_risks(battle, me, opp, sel)` を**本物の盤面**で計算 (§1.4.1)。
5. `battle.step()` → `resolve_command_at("action")`: phase=action で席 0,1 の順に `last_available = available_commands(i)`、
   `required = Any` → 席 0 で `build_observation(me)` (phase=action のまま、§1.5) → `_ProbePlayer.choose_command(obs)`。

#### 1.2.2 `_ProbePlayer.choose_command` (`:171-195`) — 反復深化
```text
t0 = now; scores = {}; last = 0; done = 0
for depth in 1..=max_depth:
   if depth > 1 && (now - t0) + last * growth > time_limit: break
   t1 = now; max_plies = depth; deadline = (depth == 1) ? None : t0 + time_limit
   match evaluate_commands(obs): Err(Abort) => break, Ok(s) => scores = s
   done = depth; last = now - t1
return (scores, done)              # _Decided 例外で持ち出し
```
- 評価: `evaluate` (+ `eval_extras` if `EVAL_*_W`)、集約 `OPP_WORST_WEIGHT>=1` で minimax、それ以外 blend (`WIN_VALUE`)。
  `has_estimate=false` (相手は推定型で構築済み・open_sheet)。`configure_sim` は §1.1。
- `max_depth = ACTION_MAX_DEPTH (2)`, `growth = DEFAULT_GROWTH (100)`, `time_limit` は agent から (`agent.py:630`)。

#### 1.2.3 探索 sim 内の割り込み交代 (重要)
`evaluate_commands` は `_searching` を立てないため、sim 内で自分の交代が要求されると
`_ProbePlayer.choose_command` (`_probing=True`) → `TreeSearchPlayer.choose_command` (`_searching=False`) →
**入れ子の完全探索** `_best_command(obs2, max_plies)` (toplevel 経路) が走る:
- `obs2 = sim.build_observation(me)` = `sim.copy()` (from_observation のため。reseed なし、rng/decision_rng とも複製)。
- `_searching=True`・`nodes=0` にしてから探索。入れ子の中の sim で再度割り込みが来たら `fallback` (= `FallbackCopy`)。
- 相手の候補は phase=switch の `available_commands(op)` (通常は交代不要 → bench 空 → from_observation 補完で
  「生存している非 active 全員の SWITCH」)。空なら `(fallback(obs2), NaN)`。
- `obs2.step(me→SWITCH_i, op→SWITCH_j)` を**ターン途中で**実行 (turn+1, 予約 → 交代フェーズ…)。相手側の
  `required_command_type` が不一致だと InvalidCommandError が `_probe` まで抜け `choose_action` が例外になる
  (offline_eval の DecisionPlayer `:270-271` のコメントが実例)。締切チェックも入れ子内で行われる。
→ fj では `InterruptMode::Nested` として再現する (§2.4)。BotPolicyPlayer / offline_eval DecisionPlayer は `Fallback`。

#### 1.2.4 後処理 (Python に残す)
`choose_action`: `penalize_risky_switches(scores, risks)` → `_best(scores, kinds, _move_values(state, own_team))`。
`choose_switch`: 候補ごとに `_probe(lead=i, time_limit/len)` の `max(scores.values())`。`avoid_stalled_move`、`heuristic_*`。

### 1.3 sim_eval (`party/sim_eval.py`) — `JpokeSimulator.play` + `BotPolicyPlayer`

`play(team, opp, seat, seed)` (`:553-586`):
1. Python: `opp_team` (推定型 `opp_build` = `meta.estimate_build`、キャッシュ)、選出
   `choose_selection(team, opp 種族)` / `choose_selection(opp_team, team 種族)`、信念 `my_belief={opp種族: 推定型}`,
   `op_belief={自分の種族: 本当の型}`。
2. `Battle(players by seat, seed, n_selected=3, terastal=False, mega_evolution=True)` (open_sheet=False) → `play_out(max_turns)`
   (= `start` → `while !finished_mut && turn < max_turns: step()`。fj `play_out` 実装済み)。
3. 結果: winner なし 0.5 / me 1.0 / 他 0.0。例外は `SimError` (incumbent 側なら相手チームごと除外、候補側なら評価不能)。

`BotPolicyPlayer.choose_command(obs)` (`:482-503`, トップ = 本物の対戦から呼ばれた時。行動・割り込み交代とも):
```text
if searching: return fallback(obs)                    # sim 内 (= FallbackCopy)。トップでは到達しない
top_calls += 1
scores = evaluate_commands(obs)                       # max_plies=1, has_estimate=(belief is not None)=常に真
if scores.empty: blind_calls += 1; return fallback(obs)   # obs.decision_rng は本物と共有 → 本物の decision_rng が進む
if obs.phase == Action: scores = penalize(scores, switch_risks(obs, me, op, obs.states[me].selected))   # 推定記入後の obs で計算
best = _best(scores, (MOVE, MEGAEVOL, SWITCH, STRUGGLE, FORCED), tiebreak(obs, op))
return best ? best.cmd : fallback(obs)
```
- `evaluate` は jpoke 既定 (extras なし)、集約は minimax 固定 (`_score_command` 未上書き)。
- `top_calls` / `blind_calls` は診断用。`bot-full` / `bot-shadow` / `minimax` 方策は §1.7。

### 1.4 後処理・評価関数の正確な定義 (ネイティブ移植対象)

1. **switch_risks(b, me, op, sel)** (`decision.py:331-354`): `att = active(op)`; `sel` 順に、自分の active または hp<=0 は skip。
   `dmg = max over att.moves (データの category≠status かつ data.power 非0) of max(calc_damages(att, mon, slot))` (初期 0)。
   `r = dmg as f64 / mon.hp as f64`; `r >= 1.0 && hp >= max_hp && (mon.item.name()==きあいのタスキ || mon.ability.name()==がんじょう)`
   なら 0.99。例外は skip (fj では unsupported 到達時も値はそのまま使う。§2.6)。
2. **penalize(scores, risks)** (`:416-424`): `SWITCH_i` で `risks.get(i,0) >= 1.0` かつ `sc ∉ {+inf,-inf}` なら `sc - SWITCH_OHKO_PENALTY`。順序保持。
3. **best(scores, kinds, tiebreak)** (`:427-456`): `heur(kind, idx) = tiebreak.get(idx, 0.0) if kind ∈ {MOVE,MEGAEVOL} else -1.0`;
   `invalid = kind∈{MOVE,MEGAEVOL} && !tiebreak.empty && idx∈tiebreak && tiebreak[idx]==0.0`。
   `cands = kinds で絞る` → `pool = ok(!invalid) or cands` → pool 非空かつ全て `-inf` なら
   `atk = pool の MOVE/MEGAEVOL で heur("MOVE", idx) > 0.05`、`pool = atk or pool`。
   key = `(sc + (MEGA_BONUS if MEGAEVOL else 0.0), heur, is_mega)`、**strict `>` の辞書式** (Python タプル比較: 最初に `!=` の要素で `>`)、先勝ち。
4. **blend(vals, w, wv)** (`:218-229`): 空→+inf; w>=1→min; 全て +inf か全て -inf → `vals[0]`;
   `fin = clamp(v, -wv, wv)`; `w*min(fin) + (1-w)*sum(fin)/len` (逐次加算)。
5. **eval_extras(b)** (`:201-215`): `boosts(s)` = active(s) が None → **extras 全体を捨てる** (Python は例外→握りつぶし);
   hp<=0 → 0; それ以外 atk+def+spa+spd+spe の段数和。`statused(s)` = team 全員で `hp>0 && ailment.name()!=None` の数。
   `boost_w * (boosts(me)-boosts(op)) as f64 + status_w * (statused(op)-statused(me)) as f64`。
6. **fill_from_belief(b, op, by)** (`sim_eval.py:379-430`): `by` は Python 側で構築して渡す
   (`for bl in belief.values(): by[bl.species]=bl; if bl.item: by.setdefault(_mega_name(..), bl)`)。
   team 順に `bl = by[mon.name()]` が無ければ skip。
   - 技: `have` = 現スロット名集合、`bl.moves` 順に 4 未満の間、未所持なら `MoveSlot::new(revealed=false)` を末尾追加。
   - 道具: `bl.item` 非空 && `!item.revealed` && `item.name() != bl.item` → active なら unregister → `ItemState::new(bl.item)`
     revealed=false → active なら register。
   - 特性: 同様。さらに `base_ability == None` なら `base_ability = bl.ability`。
   - `set_nature(bl.nature or まじめ, KeepRatio)`; `bl.evs` 非空なら現 evs に部分上書きして `set_evs(.., KeepRatio)`。
   - `active` は `get_active(op)` が例外 (active なし) なら None。
7. **tiebreak(b, op)** (`sim_eval.py:471-480`): `me_mon=active(me)`, `build = own_builds[team 添字]`, `target=active(op)`,
   `ab = target.ability.revealed && name()!=None ? Some : None`, `types = species(target.name()).types`。
   `{k: move_value(build, k, types, me_mon.moves[k].pp, ab)}`。active 欠如は空 map。
8. **move_value(build, slot, tt, pp, ab)** (`decision.py:546-561`): slot>=len(build.moves) → -1; 技不明 or `pp<=0` → -1;
   power 0 or status → 0.01; `eff = type_effectiveness(type, tt)` (tt 空なら 1.0); `ABILITY_IMMUNE[ab]==type` → 0.0;
   `stab = 1.5 if type ∈ types(resolve_species(build.species)) (メガ前の種族)`; `acc = accuracy/100 (None→1.0)`;
   `power * stab * eff * acc / 90.0` (左から)。`ABILITY_IMMUNE` は Python 定数を引数で渡す。

### 1.5 観測 `build_observation(seat)` (`core/observation_builder.py`) — fj `engine/observe.rs` (Phase 4 で実装)
- 本物の盤面から: `copy(reseed=false)` (seed・reseed_count・rng 状態を引き継ぐ。**decision_rng は本体と共有** →
  fj では「観測の decision_rng を使った消費は本体の decision_rng で行う」と規定: トップの fallback は本体側で choice)。
  `observer=seat`, `use_command_snapshot=true`, `from_observation=true`。
- 既に from_observation の盤面 (探索 sim) からは素の `copy(reseed=false)` (rng・decision_rng とも複製)。
- `_mask(1-seat)`: team 全員に (a) `nature=まじめ` + `set_evs([0;6], KeepRatio)` (**open_sheet でも実施**)、
  (b) 非テラかつ !open_sheet なら `tera_type = base_types[0]`、(c) 特性候補 2 以上の種族のみ: `!(ability.id==base_ability && revealed)`
  なら `base_ability=None`、`!ability.revealed` なら (active は解除→) `AbilityState::new(None)` revealed=false (→再登録)、
  (d) `!item.revealed` なら同様に道具を None、(e) 技は revealed のみ残し旧→新添字表を作る (pre_transform_moves も revealed のみ)。
  `selected` を `team[i].revealed` のみに。phase=selection ならここで終わり。
- `_mask_command`: 予約クリア、`required = Any (action) / Move (switch かつ second actor かつ active 生存) / None`、
  `last_available` を変換: SWITCH は対象が revealed のみ、それ以外 (STRUGGLE/FORCED は index 0 扱い) は
  `active.moves` が空なら捨て、添字表にあれば `change_index`、無ければ捨てる。最後に required で絞る。
- 席の差し替え (stub) は fj では `obs.policies[1-seat] = FirstLegal`。

### 1.6 発見事項 (bot の現挙動。パリティのため**そのまま再現**し、修正は移行後に bot 側で判断)
- F1 (§1.2.3): decision の探索 sim 内割り込み交代は入れ子の完全探索。コスト増・稀に InvalidCommandError。
- F2: decision の探索は観測マスクで相手の性格/努力値が まじめ/0 になる (推定型の nature/evs は `_switch_risks` にしか効かない)。
  sim_eval は fill_from_belief が書き戻すので効く。
- F3: 観測は相手の未登場個体を `selected` から外す → 相手の交代候補が snapshot に無く、**公開済みの相手が全員倒れると
  TOD で勝ち (+inf)**。decision では相手は先頭しか公開されないため「相手の場の個体を倒す = 勝ち」と評価される。
- F4: 反復深化は時間依存 (同じ局面でも深さが変わる)。A/B は深さ固定で比較する (§4.4)。
- F5: Python 3.11 の `sum` は単純加算 (3.12+ は補償加算で最終ビットが変わり得る)。bot が 3.12 へ上げたら A/B の比較を
  `abs<=1e-12` に緩める。

### 1.7 Python に残すもの / ネイティブ化
| 処理 | 頻度 | 扱い |
|---|---|---|
| 探索ノード (分岐・step・評価・集約)、観測、fill_from_belief、switch_risks、penalize、best、tiebreak | ノード / 判断ごと | **ネイティブ** (設定 struct) |
| `TUNABLE` 定数 (SWITCH_OHKO_PENALTY, MEGA_BONUS, DEFAULT_GROWTH, OPP_WORST_WEIGHT, WIN_VALUE, ACTION_MAX_DEPTH, EVAL_*) | 呼び出しごと | Python が `decision` の現在値から `BotParams`/`SearchConfig` を組んで渡す (席ごとに別値可 = offline_eval の apply_params と同値) |
| `_ABILITY_IMMUNE`、`by` (信念索引)、推定型 (`meta.estimate_build`)、`resolve_species` | 対戦ごと | Python で構築して引数に |
| 選出 `choose_selection` (`SEL_*`) | 対戦ごと 2 回 | Python (結果を jobs に。必要なら後で移植: §5 S5-X) |
| decision の前処理 (`_opponent_lineup`/kwargs/同期値計算)、後処理 (`penalize`/`_best`/`_move_values`/`avoid_stalled_move`) | 1 手ごと | Python のまま (1 手 1 回なので速度不要。二重実装を避ける) |
| bot-full / bot-shadow 方策 (decision 本体を観測→BattleState で呼ぶ) | — | jpoke のまま (移植しない)。必要なら `External` コールバック (遅い) |
| `minimax` 方策 (BotPolicyPlayer bot_policy=False) | — | `PolicyKind::PlainMinimax` (toplevel `best_command` そのまま) |

葉評価の Python コールバック (`EvalFn::Python`) は**作らない** (bot は不要。必要時は §6 で再検討)。

## 2. fj-search (Rust)

### 2.1 ファイル
```
crates/fj-search/src/
  lib.rs       公開 API 再輸出
  config.rs    SearchConfig, BotParams, InterruptMode, Aggregate
  eval.rs      evaluate, total_hp_ratio, eval_extras, blend, py_min
  search.rs    Searcher (§1.1 の擬似コード), iterative_deepening, 並列トップ
  fork.rs      branch_nth (並列用の事前割当分岐) + 逐次 branch との一致テスト
  policy.rs    BotPolicy (§1.3), fill_from_belief, switch_risks, penalize, best, tiebreak, move_value
  sim_eval.rs  SimJob, play, play_many (rayon)
  tests/       (単体: 手作り 1v1/2v2 盤面。jpoke との一致は tests/search の pytest)
```
依存: `fj-core`, `rayon = "1"` (workspace 依存に追加)。

### 2.2 設定
```rust
pub enum Aggregate { Minimax, Blend { w: f64, win_value: f64 } }        // OPP_WORST_WEIGHT>=1 → Minimax
pub enum InterruptMode { Fallback, Nested }                              // §1.2.3
pub struct SimOverrides { pub damage_roll: Option<DamageRoll>, pub accuracy_fix_threshold: Option<Option<i32>> }
pub struct SearchConfig {
    pub max_depth: u8,                    // 1..; 反復深化の上限
    pub time_limit: Option<Duration>,     // None = 締切なし (決定的)。depth 1 は常に完走
    pub growth: f64,                      // 次深さの見積倍率
    pub max_nodes: Option<u64>,           // jpoke max_nodes (evaluate_commands では無効 = jpoke 同様)
    pub sim: SimOverrides,                // 既定 {Average, Some(1)} = bot の configure_sim
    pub aggregate: Aggregate,
    pub boost_w: f64, pub status_w: f64,  // EVAL_BOOST_W / EVAL_STATUS_W
    pub interrupt: InterruptMode,
    pub threads: Threads,                 // Sequential | Rayon(n)。§2.5
}
pub struct BotParams { pub switch_ohko_penalty: f64, pub mega_bonus: f64,
    pub ability_immune: ArrayVec<(Ability, Type), 16>, pub kinds: CmdKindMask }
pub struct Belief { pub by_name: Vec<(Species, BeliefBuild)> }          // Python の `by` をそのまま (先頭一致で引く)
pub struct BeliefBuild { pub moves: ArrayVec<Move,4>, pub item: Item, pub ability: Ability,
    pub nature: Nature, pub evs: ArrayVec<(Stat, u8), 6> }               // nature は "" → まじめ に Python 側で正規化
```

### 2.3 探索 API
```rust
pub struct Scores(pub ArrayVec<(Command, f64), 24>);                     // 挿入順 = my_commands 順
pub enum SearchError { InvalidCommand { seat: u8, cmd: Command }, Engine(String) }
pub struct ProbeResult { pub scores: Scores, pub depth_done: u8, pub nodes: u64,
    pub depth_secs: ArrayVec<f64, 8>, pub aborted_depth: Option<u8> }

/// jpoke evaluate_commands (obs は観測済み盤面。呼び出しで obs.reseed_count と推定記入が進む = jpoke と同じ)
pub fn evaluate_commands(obs: &mut Battle, me: u8, max_plies: u8, cfg: &SearchConfig,
                         belief: Option<&Belief>, ctl: &SearchCtl) -> Result<Scores, Abort>;
/// decision `_probe` の step 以降: resolve_command_at("action") の前準備 (両席 last_available/required) →
/// build_observation(me) → 反復深化 (§1.2.2)。b は同期済みの本物の盤面 (b 自体の状態は jpoke と同じだけ変わる)
pub fn probe(b: &mut Battle, me: u8, cfg: &SearchConfig) -> Result<ProbeResult, SearchError>;
pub fn switch_risks(b: &mut Battle, me: u8, sel: &[u8]) -> ArrayVec<(u8, f64), 6>;
```
`SearchCtl { deadline: Option<Instant>, abort: AtomicU8 /* 0 なし 1 締切 2 不正コマンド */, nodes: AtomicU64 }`。

### 2.4 割り込み方策の配線
- 探索 sim の方策は分岐元 (観測) の `policies` を clone で継承する。探索開始時に `obs.policies[1-me] = FirstLegal`,
  `obs.policies[me] = FallbackCopy` (Fallback モード) or `External(nested)` (Nested モード) を設定する。
- Nested の closure (`Arc<NestedCtx>` を捕捉、atomics のみ共有):
  `obs2 = sim.copy(false)` → `obs2.policies[me] = FallbackCopy` → 新 Searcher (`searching=true`, nodes 0) で
  `best_command(obs2, max_plies)` (toplevel 経路、has_estimate=false) → command。
  締切・不正コマンドは `ctl.abort` に記録して `last_available[0]` を返す。外側は各 `step` 直後に abort を確認して `Err(Abort)`。
- **fj-core への依頼 (契約変更, 指揮者)**:
  1. `ExternalPolicy = Arc<dyn Fn(&mut Battle, u8) -> Command + Send + Sync>` (`&mut`: 本物の decision_rng を進める fallback と観測構築のため)。
  2. `Battle::try_step(cmds) -> Result<(), InvalidCommand>` (検証→実行。`step` は現状 assert で panic)。
  3. `Battle::branch_nth(&self, k: u32) -> Battle` (= 親の reseed_count を k 回進めた時点の `branch()` 結果。親は変えない)
     と `Battle::advance_reseed(n)`。fj-search の `fork.rs` で代替実装も可だが、`branch` と同一ファイルに置いて一致テストを持つ方が安全。
  4. `engine/observe.rs::build_observation` 本実装 (§1.5)。`&mut self` のまま可。
  5. `Pokemon`/効果の「生代入 + 登録付替え」ヘルパ `Battle::replace_item_raw(mon, ItemState)` / `replace_ability_raw`
     (jpoke の `mon.item = Item(x)` + unregister/register と同順。観測マスクと fill_from_belief が共用)。

### 2.5 並列化と決定性
- **逐次 (既定, `Threads::Sequential`)**: §1.1 をそのまま。jpoke と同一の scores (ビット一致)・同一 reseed 系列・同一 nodes。
- **並列 (`Rayon(n)`)**: トップの `evaluate_commands` のみ並列。分岐 (i,j) を `k = i*|opp| + j` に写し、
  子 = `obs.branch_nth(k)` (`branch_nth` は親の現在の `reseed_count` からの**相対**添字。base を足すと reseed_count≠0
  の obs = 反復深化の depth 2 以降でずれる)、終了後 `obs.advance_reseed(|my|*|opp|)`。
  各 i の集約は j 昇順で逐次 fold (py_min / blend) → **結果は逐次と完全一致**。内側の深さは各タスク内で逐次。
  - 前提: `max_nodes == None` (ノード上限での打切りは走査順依存のため、並列指定時に max_nodes があればエラー)。
  - 締切: 全タスクが `ctl.abort` を見て停止、その深さは破棄 → 完走した深さの結果は逐次と同一。どの深さまで届くかは時間依存 (jpoke も同様)。
  - 反復深化の時間見積は並列の実測 `last` を使う (growth は backend ごとに調整可能: §6)。
- **sim_eval (`play_many`)**: ジョブ単位で rayon `par_iter`、1 戦は単一スレッドで逐次方策 (探索も逐次)。結果はジョブ順。
  スレッド数・実行順に依存しない (ジョブ間で状態共有なし。データ表は static)。
- rayon は専用 `ThreadPool` (`threads` 指定時に構築・キャッシュ)。Python の OCR スレッドと競合させたくない場合は decision の
  並列を `Rayon(cores-2)` 等に制限できる。

### 2.6 BotPolicy と sim_eval
```rust
pub struct BotPolicy { pub own_builds: Arc<[PokemonBuild]>, pub belief: Option<Arc<Belief>>,
    pub params: BotParams, pub search: SearchConfig /* max_depth=1, interrupt=Fallback */, pub kind: PolicyKind }
pub enum PolicyKind { Bot /* §1.3 */, PlainMinimax /* minimax 方策 */ }
impl BotPolicy { pub fn choose(&self, b: &mut Battle, seat: u8, stats: &mut PolicyStats) -> Result<Command, SearchError>; }

pub struct SimSide { pub team: Arc<PreparedTeam>, pub selection: ArrayVec<u8,6>, pub policy: Arc<BotPolicy> }
pub struct SimJob { pub sides: [SimSide; 2] /* 席順 */, pub seed: u32, pub max_turns: i32 }
pub enum SimStatus { Ok, Unsupported, InvalidCommand, Panic(String) }
pub struct SimOutcome { pub status: SimStatus, pub winner: Option<u8>, pub turns: i32,
    pub top_calls: [u32; 2], pub blind_calls: [u32; 2], pub nanos: u64 }
pub fn play(job: &SimJob) -> SimOutcome;            // catch_unwind で Panic を捕捉
pub fn play_many(jobs: &[SimJob], threads: Option<usize>, deadline: Option<Instant>) -> Vec<Option<SimOutcome>>;  // 締切後は None
```
- `choose` (トップ): `obs = b.build_observation(seat)`; Bot は §1.3 の通り。fallback は `obs.available_commands(seat)` を候補に
  **`b.decision_rng()` で choice** (共有の再現)。`policies` 配線は `b.policies[s] = External(BotPolicy::choose を包む closure)`。
- `unsupported`: 1 戦中に `b.unsupported` (本物・探索 sim のどちらでも未移植ハンドラ到達) が立てば `SimStatus::Unsupported`
  (探索 sim のフラグは `ctl` 経由で集約)。Python 側は SimError と同じ扱い (推測で勝率を埋めない = bot 設計 1.4 と整合)。
- PreparedTeam = 構築済み `ArrayVec<Pokemon,6>` (jpoke `add_pokemon` と同手順: 構築 → evs 部分上書き → ivs)。

## 3. PyO3 面 (`fast_jpoke`)

### 3.1 モジュール構成
```
crates/fj-py/src/  lib.rs  convert.rs (名前→ID, TeamSpec, Command 文字列; diff.rs の MonSpec 解析をここへ移す)
                   errors.rs  data.rs  battle.rs  search.rs  sim.rs  diff.rs
python/fast_jpoke/ __init__.py  data.py (再輸出)  compat/{__init__,command,team,data}.py  py.typed
```

### 3.2 型と関数
```python
import fast_jpoke as fj

# --- 例外
class FastJpokeError(Exception)
class UnknownNameError(FastJpokeError, ValueError)        # 名前解決失敗 (種族/技/道具/特性/性格/場)
class InvalidCommandError(FastJpokeError, ValueError)     # jpoke InvalidCommandError 相当
class EngineError(FastJpokeError, RuntimeError)           # Rust panic を catch_unwind で変換 (PanicException=BaseException を外に出さない)

# --- データ (GIL 保持のまま。軽量)
fj.data.resolve_species(name: str) -> str                 # bot resolve_species と同規則 (完全一致→括弧除去→base+"(" 前方一致の最初 (POKEDEX 順)→そのまま)
fj.data.species(name) -> dict  # {"types": [...], "base": [6], "abilities": [...], "weight": float}
fj.data.move(name) -> dict     # {"type","category","power","accuracy"(None 可),"pp","priority"}
fj.data.type_effectiveness(atk: str, defs: Sequence[str]) -> float   # jpoke get_type_effectiveness と同値
fj.data.is_known(kind: Literal["species","move","item","ability","nature"], name) -> bool
fj.data.mega_stones() -> dict[str, dict[str, str]]       # MEGA_STONES 互換 {stone: {base: mega}}
fj.get_mega_base(mega_name: str) -> tuple[str, str] | None          # jpoke 同名 API と同値 (api_feedback 2 項目)
fj.get_mega_forms(name: str, *, loose: bool = False) -> dict[str, str]   # {stone: mega}。loose=True: 括弧なし名
    # (例 "シャリタツ") で未登録なら、strip_form(base)==name の全フォルムの和 (api_feedback 未決項目への対応)

# --- チーム
TeamSpec = Sequence[Mapping]   # PokemonBuild.to_kwargs() 形: name, nature="まじめ", level=50, ability="", item="",
                               # moves=None, tera_type=None, gender="", evs: {stat: 0..32} | [6], ivs: {stat:int} | [6]
fj.check_team(team: TeamSpec) -> list[str]                # 評価不能理由 (名前不明・技 5 個以上・未移植効果 check_supported)。空=OK
class PreparedTeam: def __init__(self, team: TeamSpec)    # 1 回解析して使い回す (UnknownNameError)

# --- 盤面
class Battle:
    def __init__(self, team0: TeamSpec | PreparedTeam, team1, *, seed: int = 0, n_selected: int = 3,
                 terastal=False, mega_evolution=True, open_sheet=False, logging=False)
    def start(self, selections: tuple[Sequence[int], Sequence[int]]) -> None
    def step(self, cmd0: str, cmd1: str) -> None          # InvalidCommandError
    def play_out(self, max_turns: int = 100, policies=("first", "first")) -> None   # "first"|"random"|BotPolicy
    def available_commands(self, seat: int) -> list[str]  # "MOVE_0" 等 (jpoke Command.name)
    # 同期 (decision._probe 用。mon = (seat, team_index))
    def set_hp(self, seat, idx, hp: int) -> None          # 直接代入 (イベントなし)
    def set_pp(self, seat, idx, slot, pp: int) -> None
    def set_ailment(self, seat, idx, name: str, force: bool = False, count: int | None = None,
                    elapsed_turns: int | None = None) -> bool   # 経過ターン (もうどく・ねむり)
    def set_last_move(self, seat, idx, name: str | None, succeeded: bool = True) -> None    # この登場で最後に行った行動
    def get_last_move(self, seat, idx) -> str | None
    def modify_stats(self, seat, idx, boosts: Mapping[str, int]) -> bool   # イベント発火あり
def set_boosts(self, seat, idx, boosts: Mapping[str, int]) -> None     # 絶対値で設定、イベントなし (盤面同期用)
    def set_type_override(self, seat, idx, types: Sequence[str] | None) -> None   # いまのタイプ全体。None = 元に戻す
    def get_type_override(self, seat, idx) -> list[str] | None
    def set_ability_activated(self, seat, idx, activated: bool = True) -> None    # 登場時 1 回の特性を使用済みにする
    def get_ability_activated(self, seat, idx) -> bool
    def set_weather(self, name, count) -> bool; def set_terrain(self, name, count) -> bool
    def activate_side_field(self, seat, name, count, amount: int | None = None) -> bool; def activate_global_field(self, name, count) -> bool
    # 参照
    turn: int; winner: int | None; finished: bool; phase: str; seed: int; unsupported: bool
    def team(self, seat) -> list[dict]   # {name, hp, max_hp, ailment, boosts, moves:[{name,pp,revealed}], item, ability, megaevolved, revealed, stats}
    def active_index(self, seat) -> int | None; def selected(self, seat) -> list[int]
    def field(self) -> dict              # {weather:(name,count), terrain:(..), global:{..}, sides:[{..},{..}]} (bot_adapter._field_state 互換)
    def calc_damages(self, atk: tuple[int,int], dfn: tuple[int,int], move: str | int, critical=False) -> list[int]
    def switch_risks(self, seat, sel: Sequence[int]) -> dict[int, float]
    def probe(self, seat: int, cfg: SearchConfig) -> ProbeResult       # GIL 解放
    def copy(self) -> Battle
    def event_logs(self, turn: int | None = None) -> list[dict]        # logging=True 時。jpoke EventLog.to_dict 互換

class SearchConfig:     # frozen
    def __init__(self, *, max_depth=2, time_limit: float | None = 1.5, growth=100.0, max_nodes=None,
                 damage_roll="average", accuracy_fix_threshold: int | None = 1,
                 opp_worst_weight=1.0, win_value=100.0, eval_boost_w=0.0, eval_status_w=0.0,
                 interrupt: Literal["fallback","nested"] = "nested", threads: int | None = None, ...)  # None=逐次。全引数は _native.pyi
class ProbeResult:      # scores: dict[str, float] (挿入順), depth: int, nodes: int, depth_seconds: list[float], aborted_depth: int | None

class BotParams:        # switch_ohko_penalty, mega_bonus, ability_immune: Mapping[str, str]
class BotPolicy:
    def __init__(self, builds: TeamSpec | PreparedTeam, belief: Mapping[str, Mapping] | None,
                 params: BotParams, search: SearchConfig | None = None, kind: Literal["bot","minimax"] = "bot")
                 # belief は Python で作った `by` ({mon 名: build kwargs})。search 既定 = max_depth=1, fallback, 締切なし

SimJob = tuple[PreparedTeam, PreparedTeam, Sequence[int], Sequence[int], BotPolicy, BotPolicy, int]  # 席順 (team0, team1, sel0, sel1, pol0, pol1, seed)
class SimOutcome:       # status: "ok"|"unsupported"|"invalid_command"|"panic", winner, turns, top_calls, blind_calls, seconds, message
fj.sim_eval_many(jobs: Sequence[SimJob], *, max_turns=100, threads: int | None = None,
                 deadline: float | None = None) -> list[SimOutcome | None]    # GIL 解放。deadline (perf_counter 秒) 超過分は None
```

### 3.3 GIL・変換・エラー規約
- GIL 解放: `probe` / `play_out` / `sim_eval_many` / `step` (重いハンドラ連鎖あり) は入力を Rust 値へ変換し終えてから
  `py.detach(|| ...)` (PyO3 0.26+ の旧 `allow_threads`)。`calc_damages` 等の軽い問い合わせは保持のまま。
- `Battle` は `#[pyclass]` (Send 必須 → `ExternalPolicy` は Send+Sync)。GIL 解放中の同一オブジェクトへの再入は PyO3 の
  借用チェックで `RuntimeError: Already borrowed` (仕様として許容、doc に明記)。
- 全エントリで `catch_unwind` → `EngineError` (メッセージに seed/turn)。`sim_eval_many` は 1 戦の panic をその戦の
  `status="panic"` にして他を続行。
- 文字列 ↔ ID は `convert.rs` に一本化 (日本語名、`""` = None)。Command は文字列 (`Command::from_name`)。
- 浮動小数は f64 → Python float (inf/NaN そのまま)。

## 4. 互換層と bot 移行

### 4.1 bot が使う jpoke 名 → 新 API
| bot 側の使用 | 箇所 | 新 API / 方針 |
|---|---|---|
| `Battle(...)`, `Player.add_pokemon`, `start`, `get_team/get_active/opponent` | decision `_probe` | `fj.Battle(team specs)`, `start(sel)`, `team()/active_index()` |
| `mon.hp = x`, `mv.pp = x`, `set_ailment`, `modify_stats`, `set_weather/terrain`, `activate_side/global_field` | decision `_sync_mon`/`_apply_field` | 同名メソッド (席・添字指定) |
| `battle.calc_damages`, `mv.data.category/power`, `mon.item/ability.name` | `_switch_risks` | `fj.Battle.switch_risks` (ネイティブ) |
| `_ProbePlayer`/`MinimaxPlayer`/`battle.step()`+`_Decided` | `_probe` | `fj.Battle.probe(0, SearchConfig)` |
| `BotPolicyPlayer`, `Battle(...).play_out`, `fill_from_belief`, `Ability/Item/Move` | sim_eval | `fj.BotPolicy` + `fj.sim_eval_many` |
| `Command` (dict キー, `.name`) | decision `_best`/`penalize`/`_to_action` | `fast_jpoke.compat.Command` (jpoke と同じ 72 名の Enum。`.name` 互換) |
| `get_mega_base`, `get_mega_forms` | team_preview, integrity, battle_msg, bot_adapter | `fj.get_mega_base/get_mega_forms` (同値。移行は任意) |
| `POKEDEX`, `MOVES`, `ITEMS`, `ABILITIES`, `NATURES`, `NATURE_MODIFIER`, `TYPES`, `LEARNSETS`, `MEGA_STONES`, `get_type_effectiveness` | vision/選出/legality/candidates 他多数 | **当面 jpoke のまま** (データ参照は速度問題なし)。`fast_jpoke.compat.data` に読み取り Mapping を用意するが移行は必須にしない |
| offline_eval `DecisionPlayer`, scripts/infer_sim, tests/inference | 評価ツール | DecisionPlayer は `BotPolicy(search=max_depth/time_limit, aggregate/extras 付き)` で置換可 (Phase 5 後半) |

方針: **drop-in (jpoke の Player/MinimaxPlayer を模倣) はしない** (フック上書き方式はノードごとに Python を呼ぶため速度目的と矛盾)。
bot 側に薄いバックエンド切替モジュールを置く。

### 4.2 bot 側アダプタ (bot リポジトリ。新規 `src/<app>/engine_fj.py`)
- `ENGINE = "jpoke" | "fast_jpoke"` (config/algorithm.json の `engine` キー、既定 jpoke → A/B 後に切替)。
- `probe_fj(state, own_team, builds, *, lead, max_depth, time_limit, growth, risks_out)`: `_probe` の 1〜3 (Python 前処理・
  同期値計算は既存関数を再利用) → `fj.Battle` 構築・同期 → `switch_risks` → `probe(0, SearchConfig(... 現在の TUNABLE 値 ...,
  interrupt="nested"))` → `{compat.Command[name]: score}` を返す。`decision._probe` は ENGINE で分岐するだけ。
- `FastSimulator` (`Simulator` プロトコル): `unevaluable` = `legality.sim_unsupported` + `fj.check_team`;
  `play` = 1 ジョブの `sim_eval_many`; `play_batch(jobs)` = `CachedSim.prefetch` 用 (ProcessPool を置換)。
  選出・信念・`by`・`BotParams` は Python で作る (`opp_build`/`choose_selection` 再利用、`PreparedTeam` をキャッシュ)。
  status≠ok は `SimError` を送出 (unsupported/panic の内訳は診断カウンタに)。
- pipeline: `JpokeSimulator` → `FastSimulator` に差し替え (policy="bot"/"minimax" のみ。bot-full/shadow は jpoke 継続)。

### 4.3 移行手順
1. fast-jpoke 側 Phase 4/5 完了 → wheel (`maturin build --release`) を bot venv に `uv pip install`。
2. bot に `engine_fj.py` + 分岐 + A/B スクリプト (下) を追加 (bot のブランチ/worktree。bot の未コミット変更には触れない)。
3. A/B 全一致 → `engine: fast_jpoke` をシャドー (algo.json shadow と同じ運用) → 本番切替。
4. 切替後に時間依存の再調整 (growth, ACTION_MAX_DEPTH=2→3 等) と F1〜F3 の修正可否を bot 側で判断 (パリティは崩れる前提)。

### 4.4 同一判断の検証 (A/B ハーネス)
- **A. 探索コア (fast-jpoke `tests/search/`, CI)**: `tests/diff` のファザーで盤面を作り、jpoke `MinimaxPlayer` 派生
  (configure_sim 付き、max_plies 1/2、blend/extras 付き派生も) の `evaluate_commands(build_observation(p))` と
  fj `evaluate_commands` を比較: scores (順序・ビット一致)、`reseed_count`、nodes。Nested モードは jpoke 側で
  `_ProbePlayer` 相当の最小クラス (`tests/search/ref_bot.py`、bot `d5589d2` の該当部分を縮約コピーし由来を明記) で比較。
  BotPolicy (sim_eval) も ref_bot.py の BotPolicyPlayer 縮約版と 1 戦丸ごと比較 (毎判断の (turn, seat, scores, cmd) トレース + 勝敗)。
  `fj.Battle.probe` / `sim_eval_many` に `trace=True` (判断トレース返却) を持たせる。
- **B. 受け入れ (bot リポジトリ `利用側 ab_engine`)**: 本物の bot コードで
  (1) 記録局面: `offline_eval.load_inputs(log_paths_from_db(limit=…))` の各ターンで `decision._probe` を jpoke / fj で実行し
  scores と `choose_action` の Action を比較。**深さ固定** (`max_depth∈{1,2}`, `time_limit=inf`)。jpoke が例外の局面は fj も
  同種例外であること。(2) sim_eval: campaign の (incumbent, 相手, seat, seed) 500 件で `JpokeSimulator.play` と
  `FastSimulator.play` の結果・判断トレース一致。
- 判定: 不一致 0 (unsupported 到達でスキップした件数は別計上し <1%)。不一致は最初のずれた判断の盤面を JSON 保存し
  `tests/diff` の first_divergence へ回す。

## 5. 作業分割・DoD・ベンチ

### 5.1 ストリーム (並列可。所有ファイル以外は編集禁止)
契約コミット後の確定版 (所有ファイル・関数・本表からの変更点) は [CONTRACT4.md](CONTRACT4.md)。

| ストリーム | 所有ファイル | 内容 | 依存 |
|---|---|---|---|
| 指揮者 (完了) | fj-core 契約 (`state/battle.rs` の ExternalPolicy/branch_nth/obs_stub, `engine/turn.rs` try_step, `engine/observe.rs` replace_*_raw/with_observation, `engine/mod.rs` InvalidCommand)、workspace `Cargo.toml`、fj-search/fj-py スケルトン | §2.4 依頼 1〜3,5 の契約 + rayon 追加 + 観測の decision_rng 共有・代役差し替え | — (最初) |
| S4-OBS | `fj-core/src/engine/observe.rs` (+ 単体テスト)、`tests/diff/test_observe.py` | §1.5 観測。jpoke `build_observation` と状態ダンプ一致 (ありじごく等の Phase 3 保留件もここで解消) | 指揮者 |
| S4-SRCH | `fj-search/src/{config,eval,search,fork}.rs`, `tests/search/test_core_parity.py` | §1.1/§1.2.2/§1.2.3/§2.5 | 指揮者 (観測は S4-OBS 完了までは start 直後盤面でテスト) |
| S4-POL | `fj-search/src/{policy,sim_eval}.rs`, `tests/search/{ref_bot.py,test_bot_parity.py}` | §1.3/§1.4/§2.6 | S4-SRCH の evaluate_commands |
| S5-PY | `fj-py/src/{convert,errors,data,battle,search,sim}.rs`, `lib.rs`, `tests/py/` | §3 | 指揮者 (data/convert は即着手可) |
| S5-COMPAT | `python/fast_jpoke/**`, `tests/compat/` | Command Enum (jpoke の 72 名を codegen)、TeamSpec ヘルパ、data Mapping、mega API の jpoke 突合 (全種族) | S5-PY の data |
| S5-BOT | bot リポジトリ: `engine_fj.py`, `decision.py`/`sim_eval.py`/`pipeline.py` の分岐, `利用側 ab_engine` | §4.2〜4.4 | S5-PY, S4-POL。**bot 所有者の了承が必要** |
| S5-BENCH | `bench/` (Rust example + Python スクリプト)、`bench/positions/*.json`, `bench/sim_jobs.json` | §5.3 | S4-POL, S5-PY |
| (任意) S5-X | `fj-search/src/selection.rs` | `choose_selection` 移植 (計測で Python 側が支配的なら) | S5-BENCH |

### 5.2 DoD
- Phase 4: `cargo test -p fj-search` (手作り盤面の単体: py_min/blend/best の境界、branch_nth と branch の一致、並列=逐次、
  締切で深さ破棄、Nested の入れ子 1 段・不正コマンド伝播) / `pytest tests/search` (A: 1000 盤面で scores ビット一致、
  BotPolicy 1 戦トレース一致 300 件) / `bash scripts/check.sh` 通過 / commit。
- Phase 5: pytest `tests/py` (API・例外・GIL 解放: 別スレッドのカウンタが `probe` 中に進む)、mega API が jpoke と全種族一致、
  wheel を bot venv (3.11 Store 版) で import 可、A/B (§4.4 B) 不一致 0、ベンチ目標達成、PROGRESS 追記。

### 5.3 ベンチ目標 (release, 16 コア機。単一スレッド値と並列値を両方記録)
| 指標 | 目標 | 備考 |
|---|---|---|
| sim_eval 1 戦 (policy=bot, depth 1, 3v3) | **≤2 ms** (中央値、1 スレッド) / 必達 ≤5 ms | 現 jpoke 220〜310 ms。内訳 (観測・分岐・step・switch_risks) を出力 |
| 181 候補 × 篩 100 相手 (+現行 100) = 18,200 戦 | ≤60 s (8 スレッド) | 予算 300 s。pipeline 1 バッチ ≈9,000 戦 ≤30 s |
| 1 手 depth 1 (decision probe) | ≤1 ms 中央値 | 現 jpoke 20〜50 ms |
| depth 2 完走 | 記録局面の 99% で ≤1.5 s (1 スレッド) | 現 jpoke 中央値 2.8 s / p95 15.8 s |
| depth 3 到達率 (time_limit 1.5 s) | 計測・報告 (目安: 並列 8 で過半) | growth は実測で再設定 |
| Battle clone / branch | <1 µs | 既定 PLAN 目標 |
バイナリサイズ・メモリは報告のみ。比較は jpoke 同局面同深さ。

## 6. 未決事項 (指揮者 / bot 所有者の判断待ち)
1. F1 (入れ子探索): パリティ確認後に bot を `interrupt="fallback"` へ変えるか (速度・例外の面で推奨)。F2/F3 の修正も同様。
2. 2 ms/戦 の定義: 1 スレッド中央値とした (見積: 1 判断 ≈ 分岐 25〜100 × 2〜4 µs、1 戦 ≈ 30〜40 判断 → 2〜10 ms)。厳しければ必達 5 ms + 並列で予算達成を正とする。
3. fj-core 契約変更 (§2.4 の 1〜3, 5) と observe.rs の担当割当 (Phase 3 統合後に着手)。
4. bot リポジトリの改変 (S5-BOT) の可否と担当。bot には未コミット変更 (`party/update_policy.py` 等) がある。
5. `rayon` の取得 (`~/.cargo/registry` に未キャッシュ。ネットワーク取得が必要)。
6. A/B の参照実装: fast-jpoke 側に bot ロジックの縮約コピー (`ref_bot.py`) を置くこと (二重管理。bot 側 B で最終確認)。
7. `get_mega_forms(loose=True)` の追加可否 (シャリタツ問題への対応案)。
8. 時間依存パラメータ (growth=100 は Python 用) を fj 切替時に変えるか (判断は変わるが意図どおりの改善)。

## 指揮者の決定 (2026-12-20)
1. F1〜F3 は移行時点ではそのまま再現 (A/B 一致を優先)。bot 側の改善候補として最終報告に挙げる。
2. 2ms/戦 = 1 スレッド・release の中央値。
3. fj-core 契約変更 (ExternalPolicy &mut, try_step, branch_nth, 置換ヘルパ) は Phase 4 冒頭の契約エージェントが担当。observe.rs は Phase 3 統合で実装済みのものを前提にする。
4. (2026-12-21 改訂) bot を含む他リポジトリは一切変更しない。S5-BOT の切替モジュール (`engine_fj.py` 相当) と A/B スクリプトは fast-jpoke 側 (`利用側アダプタ`, `利用側 ab_engine`) に置き、bot を読み取り専用で import して検証する。bot への組み込みはユーザーが行う (手順を docs に記載)。
5. rayon 等 crates.io からの取得は可。
6. bot 方策のネイティブ再実装 (fj-search) は fast-jpoke 側に置く。bot の該当コード行を doc コメントで参照し、A/B テストで乖離を検知する。
7. get_mega_forms の loose オプションは可。
8. growth 等の時間依存パラメータの再調整は行わない (ユーザーへの申し送り)。
