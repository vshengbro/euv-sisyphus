use super::*;

#[test]
fn mountain_zones_scale_slope_friction_and_multipliers() {
    let z0: MountainZone = MountainZone::from_altitude(5.0);
    let z1: MountainZone = MountainZone::from_altitude(32.0);
    let z2: MountainZone = MountainZone::from_altitude(60.0);
    let z3: MountainZone = MountainZone::from_altitude(88.0);
    assert_eq!(z0, MountainZone::TartarusFoothills);
    assert_eq!(z1, MountainZone::ScorchedRidge);
    assert_eq!(z2, MountainZone::CloudSpire);
    assert_eq!(z3, MountainZone::OlympusThreshold);
    assert!(z0.slope_degrees() < z1.slope_degrees());
    assert!(z1.slope_degrees() < z2.slope_degrees());
    assert!(z2.slope_degrees() < z3.slope_degrees());
    assert!(z0.friction() < z3.friction());
    assert!(z0.base_multiplier() < z3.base_multiplier());
    assert_eq!(MountainZone::all().len(), 4);
}

#[test]
fn stride_rhythm_sweet_spot_awards_perfect_stride_and_lower_stamina_cost() {
    let mut flow_perfect: FlowEngine = FlowEngine::create();
    flow_perfect.set_stride_phase(0.50);
    assert!(flow_perfect.is_stride_sweet_spot(false));
    let out_perfect: PushOutcome =
        flow_perfect.push_stone(10.0, 0.0, School::Stoicism, false, false);
    let mut flow_off: FlowEngine = FlowEngine::create();
    flow_off.set_stride_phase(0.05);
    assert!(!flow_off.is_stride_sweet_spot(false));
    let out_off: PushOutcome = flow_off.push_stone(10.0, 0.0, School::Stoicism, false, false);
    match out_perfect {
        PushOutcome::Climbed { stride, .. } => assert_eq!(stride, StrideQuality::Perfect),
        _ => panic!("expected Climbed outcome"),
    }
    match out_off {
        PushOutcome::Climbed { stride, .. } => assert_eq!(stride, StrideQuality::Normal),
        _ => panic!("expected Climbed outcome"),
    }
    assert!(flow_perfect.get_altitude() > flow_off.get_altitude());
    assert!(flow_perfect.get_stamina() > flow_off.get_stamina());
    assert_eq!(flow_perfect.get_stride_streak(), 1);
    assert_eq!(flow_perfect.get_total_perfect_strides(), 1);
}

#[test]
fn titan_surge_requires_momentum_and_boosts_flow_multiplier() {
    let mut flow: FlowEngine = FlowEngine::create();
    assert!(!flow.can_activate_surge());
    flow.set_momentum(0.75);
    flow.set_stamina(80.0);
    assert!(flow.can_activate_surge());
    let base_mult: f64 = flow.flow_multiplier();
    assert!(flow.activate_surge(School::Hedonism, true));
    assert!(flow.get_surge_secs() > 4.0);
    assert!(flow.flow_multiplier() > base_mult * 1.8);
}

#[test]
fn rollback_desperate_catch_saves_pot_or_tumble_grants_tragic_resolve() {
    let mut flow_save: FlowEngine = FlowEngine::create();
    flow_save.set_altitude(70.0);
    flow_save.set_pending_pot(500.0);
    flow_save.set_rollback_active(true);
    flow_save.set_rollback_timer(0.8);
    let saved: PushOutcome = flow_save.attempt_desperate_catch(School::Stoicism, true);
    match saved {
        PushOutcome::DesperateCatchSaved {
            salvaged_pot,
            adrenaline_bonus,
        } => {
            assert!(salvaged_pot >= 320.0);
            assert!(adrenaline_bonus > 0.0);
        }
        _ => panic!("expected DesperateCatchSaved"),
    }
    assert!(!flow_save.get_rollback_active());
    assert_eq!(flow_save.get_total_near_miss_saves(), 1);
    assert!(flow_save.get_pending_pot() >= 320.0);
    let mut flow_fail: FlowEngine = FlowEngine::create();
    flow_fail.set_altitude(75.0);
    flow_fail.set_pending_pot(400.0);
    flow_fail.set_rollback_active(true);
    flow_fail.set_rollback_timer(0.05);
    let collapsed: Option<PushOutcome> = flow_fail.tick(0.10, School::Absurdism, false);
    assert!(collapsed.is_some());
    if let Some(PushOutcome::EntropyCollapse {
        lost_pot,
        tragic_resolve_gained,
    }) = collapsed
    {
        assert!(lost_pot >= 399.0);
        assert!(tragic_resolve_gained >= 2);
    } else {
        panic!("expected EntropyCollapse on expired rollback timer");
    }
    assert_eq!(flow_fail.get_altitude(), 0.0);
    assert_eq!(flow_fail.get_pending_pot(), 0.0);
    assert_eq!(flow_fail.get_total_collapses(), 1);
}

#[test]
fn weather_cycles_and_modifies_gameplay_parameters() {
    let mut flow: FlowEngine = FlowEngine::create();
    let initial: WeatherKind = flow.get_weather();
    assert_eq!(WeatherKind::all().len(), 4);
    flow.set_weather_timer(0.05);
    let _: Option<PushOutcome> = flow.tick(0.10, School::Stoicism, false);
    assert_ne!(flow.get_weather(), initial);
    assert!(WeatherKind::DivineEclipse.crit_bonus() > 0.0);
    assert!(WeatherKind::AshStorm.yield_mult() > 1.0);
    assert!(WeatherKind::SolarGale.speed_mult() > 1.0);
}
