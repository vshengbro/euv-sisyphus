use super::*;

#[test]
fn five_doctrines_and_ten_dilemmas_are_complete_and_distinct() {
    let schools: [School; 5] = School::all();
    assert_eq!(schools.len(), 5);
    assert!(schools.contains(&School::Stoicism));
    assert!(schools.contains(&School::Absurdism));
    assert!(schools.contains(&School::Hedonism));
    assert!(schools.contains(&School::Nihilism));
    assert!(schools.contains(&School::Pragmatism));
    for sc in schools {
        assert!(!sc.name_zh().is_empty());
        assert!(!sc.desc_zh().is_empty());
        assert!(!sc.tradeoff_zh().is_empty());
    }
    let dilemmas: [DilemmaKind; 10] = DilemmaKind::all();
    assert_eq!(dilemmas.len(), 10);
    for dil in dilemmas {
        let (title, desc, opt_a, opt_b): (&str, &str, &str, &str) = dil.copy_zh();
        assert!(!title.is_empty());
        assert!(!desc.is_empty());
        assert!(!opt_a.is_empty());
        assert!(!opt_b.is_empty());
    }
}

#[test]
fn achievements_codex_tragic_resolve_and_run_history_scale_meta_progression() {
    let mut pres: PrestigeState = PrestigeState::create();
    let base_mult: f64 = pres.global_multiplier();
    pres.record_tumble_resolve(5);
    assert!(pres.global_multiplier() > base_mult);
    assert_eq!(AchievementId::all().len(), 12);
    assert!(CodexCatalog::count() >= 8);
    let (author, title, quote): (&str, &str, &str) = CodexCatalog::entry(0);
    assert!(!author.is_empty());
    assert!(!title.is_empty());
    assert!(!quote.is_empty());
    let mut flow: FlowEngine = FlowEngine::create();
    flow.set_total_pushes(20);
    flow.set_best_stride_streak(6);
    flow.set_ever_flowed(true);
    flow.set_total_near_miss_saves(2);
    flow.set_total_summits(1);
    let mut port: Portfolio = Portfolio::create();
    port.add_essence(5000.0);
    port.set_total_arbitrage_profit(600.0);
    let _: bool = port.unlock_relic(RelicKind::ChalkOfAtlas);
    let newly: Vec<AchievementId> = pres.evaluate_achievements(&flow, &port);
    assert!(!newly.is_empty());
    assert!(AchievementId::count_unlocked(pres.get_achievement_mask()) >= 5);
    for idx in 0..14_u32 {
        pres.record_run_history(RunRecord {
            ascension_num: idx + 1,
            school: School::Absurdism,
            run_essence: 2000.0 * (idx + 1) as f64,
            summits: 2,
            near_misses: 1,
            play_secs: 180.0,
        });
    }
    assert_eq!(pres.get_run_history().len(), 10);
    assert_eq!(pres.get_run_history()[0].get_ascension_num(), 5);
}
