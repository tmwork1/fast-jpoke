"""integrations (poke-champ-bot バックエンド) のテスト共通部。ネイティブが古い/無ければ skip。bot が要るテストは `bot` fixture。"""
from __future__ import annotations

import sys

import pytest

n = pytest.importorskip("fast_jpoke._native")
if not hasattr(n, "sim_eval_many"):
    pytest.skip("fast_jpoke._native が古い (Phase 5 API なし)", allow_module_level=True)


@pytest.fixture(scope="session")
def bot():
    """poke-champ-bot (読み取り専用)。無ければ skip。bytecode は書かない。"""
    sys.dont_write_bytecode = True
    from fast_jpoke.integrations.poke_champ_bot import _bot
    if not _bot.ensure_importable():
        pytest.skip("poke-champ-bot が無い")
    try:
        from poke_champ_bot import battle_state, decision
        from poke_champ_bot.party import sim_eval
    except Exception as e:   # noqa: BLE001 - bot の依存 (jpoke 等) が無い環境
        pytest.skip(f"poke-champ-bot を import できない: {e!r}"[:200])
    return {"bs": battle_state, "decision": decision, "sim_eval": sim_eval}
