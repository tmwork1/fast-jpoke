//! 探索専用: 1 回の step の中の「確率の分かれ目」を記録し、指定した結果で進める台本 (jpoke に無い)。
//!
//! `Battle::chance` が Some の間だけ、命中判定と撃破乱数が分かれ目になる (`engine/move_exec.rs`)。探索は台本なしで 1 回進めて
//! 分かれ目を知り、同じ盤面・同じ乱数から結果を 1 つずつ変えて進め直す。None なら従来どおり。

use arrayvec::ArrayVec;

use super::Command;

/// 1 回の step で分ける数の上限。超えた分は分けない (`accuracy_fix_threshold`・平均ダメージに従う)。
pub const MAX_CHANCE_POINTS: usize = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChanceScript {
    /// 先頭からの結果の指定。尽きたら分かれ目ごとの既定の結果で進む。
    forced: ArrayVec<bool, MAX_CHANCE_POINTS>,
    /// 通った分かれ目の (結果, その結果の確率)。
    pub taken: ArrayVec<(bool, f64), MAX_CHANCE_POINTS>,
    /// 途中の交代先の指定と記録 (それまでに通った分かれ目の数, 手)。同じ道筋の選択を読み直さないため。
    replay: ArrayVec<Command, 4>,
    made: ArrayVec<(usize, Command), 4>,
}

impl ChanceScript {
    /// 確率 `p` で真になる分かれ目を 1 つ通る。上限を超えたら None (分けない)。
    pub fn pass(&mut self, p: f64, default: bool) -> Option<bool> {
        if self.taken.is_full() {
            return None;
        }
        let r = *self.forced.get(self.taken.len()).unwrap_or(&default);
        self.taken.push((r, if r { p } else { 1.0 - p }));
        Some(r)
    }
    /// この道筋の確率。
    pub fn weight(&self) -> f64 {
        self.taken.iter().map(|t| t.1).product()
    }
    /// まだ通っていない道筋: 指定の後の分かれ目を 1 つだけ逆にした台本と、その先全体の確率。
    pub fn alternatives(&self) -> ArrayVec<(ChanceScript, f64), MAX_CHANCE_POINTS> {
        (self.forced.len()..self.taken.len())
            .map(|i| {
                let mut forced: ArrayVec<bool, MAX_CHANCE_POINTS> =
                    self.taken[..i].iter().map(|t| t.0).collect();
                forced.push(!self.taken[i].0);
                let mass =
                    self.taken[..i].iter().map(|t| t.1).product::<f64>() * (1.0 - self.taken[i].1);
                let replay = self.made.iter().filter(|m| m.0 <= i).map(|m| m.1).collect();
                let s = ChanceScript {
                    forced,
                    replay,
                    ..Default::default()
                };
                (s, mass)
            })
            .collect()
    }
    /// 指定済みの交代先 (あれば記録にも残す)。
    pub fn replay_choice(&mut self) -> Option<Command> {
        let c = *self.replay.get(self.made.len())?;
        self.record_choice(c);
        Some(c)
    }
    pub fn record_choice(&mut self, c: Command) {
        let _ = self.made.try_push((self.taken.len(), c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 分かれ目 2 つ (外れたら 2 つ目は無い) の木を全部たどると、確率の合計が 1 になる。
    #[test]
    fn alternatives_cover_the_tree() {
        let run = |mut s: ChanceScript| {
            if s.pass(0.9, true) == Some(true) {
                s.pass(0.25, false);
            }
            s
        };
        let (mut todo, mut out) = (vec![ChanceScript::default()], vec![]);
        while let Some(s) = todo.pop() {
            let s = run(s);
            todo.extend(s.alternatives().into_iter().map(|a| a.0));
            out.push((s.taken.iter().map(|t| t.0).collect::<Vec<_>>(), s.weight()));
        }
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].0, vec![true, false]);
        assert!((out.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-12);
        let ko = out.iter().find(|x| x.0 == [true, true]).unwrap();
        assert!((ko.1 - 0.225).abs() < 1e-12);
    }
}
