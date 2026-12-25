use super::*;

#[test]
fn relics_unlock_and_activate_doctrine_and_pair_synergies() {
    let mut port: Portfolio = Portfolio::create();
    assert_eq!(RelicKind::all().len(), 6);
    assert_eq!(SynergyKind::all().len(), 7);
    assert_eq!(port.owned_relic_count(), 0);
    assert!(port.unlock_relic(RelicKind::ChalkOfAtlas));
    assert!(!port.unlock_relic(RelicKind::ChalkOfAtlas));
    assert!(port.has_relic(RelicKind::ChalkOfAtlas));
    let stoic_syn: Vec<SynergyKind> =
        SynergyKind::active_for(School::Stoicism, port.get_relic_mask());
    assert!(stoic_syn.contains(&SynergyKind::StoicBastion));
    assert!(port.unlock_relic(RelicKind::HermesSandals));
    let pair_syn: Vec<SynergyKind> =
        SynergyKind::active_for(School::Stoicism, port.get_relic_mask());
    assert!(pair_syn.contains(&SynergyKind::PerpetualStride));
    assert!(port.unlock_relic(RelicKind::OuroborosSeal));
    port.reset_for_ascension_with_relics();
    assert!(port.has_relic(RelicKind::OuroborosSeal));
    assert_eq!(port.asset_count(AssetKind::Labor), 2);
}

#[test]
fn contrarian_short_hedge_profits_in_market_crash() {
    let mut port: Portfolio = Portfolio::create();
    port.add_essence(1000.0);
    let stake: f64 = port.open_short_hedge(200.0);
    assert!(stake >= 300.0);
    assert!(port.short_unrealized_pnl(100.0) > 0.0);
    let (payout, net): (f64, f64) = port.close_short_hedge(100.0, 1.4);
    assert!(payout > stake);
    assert!(net > 0.0);
    assert!(port.get_total_arbitrage_profit() >= net);
    assert!(port.get_best_single_trade() >= net);
    assert_eq!(port.get_short_stake(), 0.0);
}

#[test]
fn pragmatic_discount_lowers_asset_cost_and_ring_market_preserves_length() {
    let mut port: Portfolio = Portfolio::create();
    port.add_essence(500.0);
    let full_cost: f64 = port.asset_cost(AssetKind::Capital);
    let disc_cost: f64 = port.asset_cost_with_discount(AssetKind::Capital, 0.15);
    assert!(disc_cost < full_cost);
    assert!(port.buy_asset_with_discount(AssetKind::Capital, 0.15));
    assert_eq!(port.asset_count(AssetKind::Capital), 1);
    let mut market: MarketEngine = MarketEngine::create();
    for _ in 0..240 {
        market.update(0.25, false, true);
    }
    assert_eq!(market.get_history().len(), MARKET_HISTORY_LEN);
    assert!(market.get_volatility_index() >= 0.0);
}
