"""fast-jpoke: jpoke の Rust + PyO3 移植。

主要 API (PHASE4_5 §3.2): `Battle`, `PreparedTeam`, `check_team`, `SearchConfig`, `ProbeResult`, `BotParams`,
`BotPolicy`, `SimOutcome`, `sim_eval_many`, `calc_lethal` / `LethalHitResult`, 例外 (`FastJpokeError` ほか)、`get_mega_base` / `get_mega_forms`、
データ問い合わせ `fast_jpoke.data`。jpoke 互換層は `fast_jpoke.compat`。
"""
from fast_jpoke import _native
from fast_jpoke._native import version

_NATIVE_NAMES = (
    "FastJpokeError", "UnknownNameError", "InvalidCommandError", "EngineError", "MoveIndexError",
    "check_team", "PreparedTeam", "Battle",
    "SearchConfig", "ProbeResult", "BotParams", "BotPolicy",
    "SimOutcome", "sim_eval_many", "calc_lethal", "LethalHitResult", "solve_matrix_game",
    "value_feature_names",
)

try:
    from fast_jpoke._native import (  # noqa: F401
        Battle,
        BotParams,
        BotPolicy,
        EngineError,
        FastJpokeError,
        InvalidCommandError,
        MoveIndexError,
        PreparedTeam,
        ProbeResult,
        SearchConfig,
        SimOutcome,
        LethalHitResult,
        UnknownNameError,
        calc_lethal,
        check_team,
        sim_eval_many,
        solve_matrix_game,
        value_feature_names,
    )
except ImportError:  # 古いネイティブビルド (S5-PY 未マージ等): あるものだけ公開する
    for _name in _NATIVE_NAMES:
        if hasattr(_native, _name):
            globals()[_name] = getattr(_native, _name)
    del _name

from fast_jpoke import data  # noqa: E402
from fast_jpoke.observation import ObservationEstimate  # noqa: E402
from fast_jpoke.compat.mega import get_mega_base, get_mega_forms  # noqa: E402  (ネイティブ優先)

__version__ = version()

__all__ = [
    "version", "__version__", "data", "get_mega_base", "get_mega_forms", "ObservationEstimate",
    *(n for n in _NATIVE_NAMES if n in globals()),
]
