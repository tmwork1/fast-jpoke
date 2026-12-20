"""`ObservationEstimate`: jpoke `jpoke.ObservationEstimate` と同じ形の推定値 (推定型)。

`fast_jpoke.Battle.set_observation_estimates(observer, {相手 team の添字: ObservationEstimate})` で登録すると、
`observer` 視点の観測 (`probe` の探索を含む) が相手の未公開情報を既定値 (まじめ・努力値0・特性/持ち物なし・
未公開の技なし・未登場は選出外) ではなくこの値で埋める (公開済みの情報は上書きしない)。
`set_observation_estimates` は jpoke の `ObservationEstimate` や同じキーの dict もそのまま受ける。
"""
from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass

__all__ = ["ObservationEstimate"]


@dataclass(frozen=True)
class ObservationEstimate:
    """観測で隠す相手 1 体の推定値 (jpoke `ObservationEstimate` と同じ属性・意味)。

    Attributes:
        nature: 性格。None なら まじめ
        evs: 努力値 (0〜32)。6 要素リスト (全置換) か `{stat: 値}` (未指定は 0)。None なら全て 0
        item: 未公開の持ち物の推定。None なら持ち物なし
        ability: 未公開の特性の推定。None なら特性なし
        moves: 公開済みの技の後ろに補う技 (計 4 つまで)。補った技は相手の候補手 (MOVE_x) に加わる
        selected: True なら未登場の個体も観測の相手の選出に残す (選出数まで)。控えへの交代も相手の候補手に加わる
    """
    nature: str | None = None
    evs: Sequence[int] | Mapping[str, int] | None = None
    item: str | None = None
    ability: str | None = None
    moves: Sequence[str] | None = None
    selected: bool = False
