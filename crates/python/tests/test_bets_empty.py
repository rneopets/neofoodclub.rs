from neofoodclub import NeoFoodClub


def test_empty_bets_is_crazy_false(nfc: NeoFoodClub) -> None:
    bets = nfc.make_bets_from_binaries([])
    assert len(bets) == 0
    assert bets.is_crazy is False


def test_empty_bets_most_likely_winner_none(nfc: NeoFoodClub) -> None:
    bets = nfc.make_bets_from_binaries([])
    assert bets.odds.most_likely_winner is None


def test_non_empty_bets_most_likely_winner(nfc: NeoFoodClub) -> None:
    bets = nfc.make_bets_from_binaries([0x1, 0x10])
    assert bets.odds.most_likely_winner is not None
