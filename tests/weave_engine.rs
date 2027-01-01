//! Engine tests for the Weave Engine: cooldown, mapping, inactive pass-through,
//! and persistence (spec user stories US2, US3, US4).

use eso_weave::config::{self, Settings};
use eso_weave::input::mock::MockBackend;
use eso_weave::input::{
    Action, BindingTable, CombatChordPlan, Decision, InputBackend, InputEngine, InputError, Key,
    KeyEvent, KeyboardControl, ModifierSet, MouseButton, MouseControl, NativeAction,
    NativeBindingSet, NativeBindingState, NativeChord, NativeControl, NativeInput,
    NativeInputEvent, NativeModifier, Origin, Transition,
};
use eso_weave::pixelbus::{
    ActiveBar, CombatSignal, CooldownSet, LifeState, MenuSurface, MovementSignal,
    QuickslotClassification, QuickslotPotionAvailability, QuickslotState, ResourceLevel,
    ResourceSet, RollDodgeState, SlotCooldown, TravelState, UltimateTelemetry, UltimateValue,
    WeaponBarSignal, WeaponClass, WorldState,
};
use eso_weave::weave::types::{InputOp, TimingConfig, WeaveType};
use eso_weave::weave::{
    effective_timing, heavy_preset, MockSink, RealSink, WeaveConfig, WeaveEngine, WeaveSink,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn down(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        transition: Transition::Down,
        origin: Origin::Real,
    }
}

fn open_input_safety(input: &InputEngine) {
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_roll_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    input.set_menu_gated(false);
}

fn open_weave_safety(engine: &mut WeaveEngine) {
    engine.set_life(LifeState::Alive);
    engine.set_roll_dodge(RollDodgeState::Inactive);
    engine.set_world(WorldState::Active);
    engine.set_travel(TravelState::Inactive);
}

struct GateClosingBackend {
    inner: MockBackend,
    input: Arc<InputEngine>,
    closed: AtomicBool,
}

struct FailFirstModifierReleaseBackend {
    inner: MockBackend,
    failed: AtomicBool,
}

impl InputBackend for FailFirstModifierReleaseBackend {
    fn synthesize(&self, key: Key, transition: Transition) -> Result<(), InputError> {
        self.inner.synthesize(key, transition)
    }

    fn synthesize_mouse(
        &self,
        button: MouseButton,
        transition: Transition,
    ) -> Result<(), InputError> {
        self.inner.synthesize_mouse(button, transition)
    }

    fn synthesize_native(
        &self,
        control: NativeControl,
        transition: Transition,
    ) -> Result<(), InputError> {
        self.inner.synthesize_native(control, transition)
    }

    fn synthesize_modifier(
        &self,
        modifier: NativeModifier,
        transition: Transition,
    ) -> Result<(), InputError> {
        self.inner.synthesize_modifier(modifier, transition)?;
        if transition == Transition::Up && !self.failed.swap(true, Ordering::AcqRel) {
            return Err(InputError::Synth(
                "injected modifier release failure".to_string(),
            ));
        }
        Ok(())
    }

    fn run(&self, _engine: Arc<InputEngine>) -> Result<(), InputError> {
        Ok(())
    }
}

impl GateClosingBackend {
    fn close_after_first_down(&self, transition: Transition) {
        if transition == Transition::Down && !self.closed.swap(true, Ordering::AcqRel) {
            self.input.set_menu_gated(true);
        }
    }
}

impl InputBackend for GateClosingBackend {
    fn synthesize(&self, key: Key, transition: Transition) -> Result<(), InputError> {
        self.inner.synthesize(key, transition)?;
        self.close_after_first_down(transition);
        Ok(())
    }

    fn synthesize_mouse(
        &self,
        button: MouseButton,
        transition: Transition,
    ) -> Result<(), InputError> {
        self.inner.synthesize_mouse(button, transition)?;
        self.close_after_first_down(transition);
        Ok(())
    }

    fn synthesize_native(
        &self,
        control: NativeControl,
        transition: Transition,
    ) -> Result<(), InputError> {
        self.inner.synthesize_native(control, transition)?;
        self.close_after_first_down(transition);
        Ok(())
    }

    fn synthesize_modifier(
        &self,
        modifier: NativeModifier,
        transition: Transition,
    ) -> Result<(), InputError> {
        self.inner.synthesize_modifier(modifier, transition)?;
        self.close_after_first_down(transition);
        Ok(())
    }

    fn run(&self, _engine: Arc<InputEngine>) -> Result<(), InputError> {
        Ok(())
    }
}

fn plan() -> CombatChordPlan {
    CombatChordPlan {
        skill: NativeChord {
            primary: NativeControl::Keyboard(KeyboardControl::Digit1),
            modifiers: ModifierSet::EMPTY,
        },
        attack: Some(NativeChord {
            primary: NativeControl::Mouse(MouseControl::Left),
            modifiers: ModifierSet::EMPTY,
        }),
        block: Some(NativeChord {
            primary: NativeControl::Mouse(MouseControl::Right),
            modifiers: ModifierSet::EMPTY,
        }),
    }
}

fn install_native(input: &InputEngine) {
    let mut bindings = NativeBindingSet::new_unavailable();
    for (action, key) in [
        (NativeAction::Skill1, KeyboardControl::Digit1),
        (NativeAction::Ultimate, KeyboardControl::R),
    ] {
        bindings.set(
            action,
            NativeBindingState::Valid(NativeChord {
                primary: NativeControl::Keyboard(key),
                modifiers: ModifierSet::EMPTY,
            }),
        );
    }
    bindings.set(
        NativeAction::Attack,
        NativeBindingState::Valid(plan().attack.unwrap()),
    );
    bindings.set(
        NativeAction::Block,
        NativeBindingState::Valid(plan().block.unwrap()),
    );
    input.set_native_bindings(bindings);
}

#[test]
fn s120_equivalent_binding_evidence_preserves_pending_output_and_changes_cancel() {
    for changed in [false, true] {
        let (input, rx) = InputEngine::new(BindingTable::default(), 4);
        open_input_safety(&input);
        install_native(&input);
        let weave = WeaveEngine::new(WeaveConfig::default());
        weave.apply_activity(&input);
        assert_eq!(input.classify(down(Key::Digit1)), Decision::Suppress);
        let queued = rx.try_recv_authorized().unwrap();
        let backend = MockBackend::new();
        let captured = backend.synthesized_native.clone();
        let mut sink = RealSink::new(backend, input.weave_gates());
        sink.set_admitted_epoch(queued.authorization_epoch());
        sink.begin_sequence();
        let plan = queued.combat_plan().unwrap();
        sink.emit(InputOp::Chord(plan.attack.unwrap(), Transition::Down));
        if changed {
            input.set_native_bindings(NativeBindingSet::new_unavailable());
            assert_ne!(input.authorization_epoch(), queued.authorization_epoch());
        } else {
            install_native(&input);
            weave.apply_activity(&input);
            assert_eq!(input.authorization_epoch(), queued.authorization_epoch());
        }
        sink.wait(10);
        sink.emit(InputOp::Chord(plan.attack.unwrap(), Transition::Up));
        sink.emit(InputOp::Chord(plan.skill, Transition::Down));
        sink.emit(InputOp::Chord(plan.skill, Transition::Up));
        let output = captured.lock().unwrap();
        assert_eq!(
            &output[..2],
            &[
                (plan.attack.unwrap().primary, Transition::Down),
                (plan.attack.unwrap().primary, Transition::Up)
            ]
        );
        if changed {
            assert_eq!(output.len(), 2);
        } else {
            assert_eq!(
                &output[2..],
                &[
                    (plan.skill.primary, Transition::Down),
                    (plan.skill.primary, Transition::Up)
                ]
            );
        }
    }
}

#[test]
fn native_chord_sink_owns_only_missing_modifiers_in_canonical_order() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    open_input_safety(&input);
    let backend = MockBackend::new();
    let native = Arc::clone(&backend.synthesized_native);
    let modifiers = Arc::clone(&backend.synthesized_modifiers);
    let mut sink = RealSink::new(backend, input.weave_gates());
    sink.begin_sequence();
    let chord = NativeChord {
        primary: NativeControl::Keyboard(KeyboardControl::K),
        modifiers: ModifierSet::CONTROL | ModifierSet::ALT | ModifierSet::SHIFT,
    };
    sink.emit(InputOp::Chord(chord, Transition::Down));
    sink.emit(InputOp::Chord(chord, Transition::Up));
    assert_eq!(
        *modifiers.lock().unwrap(),
        vec![
            (NativeModifier::Control, Transition::Down),
            (NativeModifier::Alt, Transition::Down),
            (NativeModifier::Shift, Transition::Down),
            (NativeModifier::Shift, Transition::Up),
            (NativeModifier::Alt, Transition::Up),
            (NativeModifier::Control, Transition::Up),
        ]
    );
    assert_eq!(
        *native.lock().unwrap(),
        vec![
            (chord.primary, Transition::Down),
            (chord.primary, Transition::Up),
        ]
    );
}

#[test]
fn s137_closure_during_modifier_down_releases_only_the_owned_modifier() {
    for requested in [
        ModifierSet::SHIFT,
        ModifierSet::SHIFT | ModifierSet::COMMAND,
    ] {
        let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
        let input = Arc::new(input);
        open_input_safety(&input);
        let inner = MockBackend::new();
        let native = Arc::clone(&inner.synthesized_native);
        let modifiers = Arc::clone(&inner.synthesized_modifiers);
        let backend = GateClosingBackend {
            inner,
            input: Arc::clone(&input),
            closed: AtomicBool::new(false),
        };
        let mut sink = RealSink::new(backend, input.weave_gates());
        let chord = NativeChord {
            primary: plan().skill.primary,
            modifiers: requested,
        };
        sink.begin_sequence();
        sink.emit(InputOp::Chord(chord, Transition::Down));
        input.set_menu_gated(false);
        sink.wait(0);
        sink.emit(InputOp::Chord(plan().skill, Transition::Down));
        assert!(!sink.sequence_emitted());
        assert!(native.lock().unwrap().is_empty());
        assert_eq!(
            *modifiers.lock().unwrap(),
            [
                (NativeModifier::Shift, Transition::Down),
                (NativeModifier::Shift, Transition::Up),
            ]
        );
    }
}

#[test]
fn native_chord_sink_retains_a_failed_modifier_release_for_later_cleanup() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    open_input_safety(&input);
    let inner = MockBackend::new();
    let native = Arc::clone(&inner.synthesized_native);
    let modifiers = Arc::clone(&inner.synthesized_modifiers);
    let backend = FailFirstModifierReleaseBackend {
        inner,
        failed: AtomicBool::new(false),
    };
    let mut sink = RealSink::new(backend, input.weave_gates());
    let chord = NativeChord {
        primary: NativeControl::Keyboard(KeyboardControl::K),
        modifiers: ModifierSet::SHIFT,
    };

    sink.begin_sequence();
    sink.emit(InputOp::Chord(chord, Transition::Down));
    sink.emit(InputOp::Chord(chord, Transition::Up));
    sink.begin_sequence();
    sink.emit(InputOp::Chord(chord, Transition::Down));
    sink.emit(InputOp::Chord(chord, Transition::Up));

    assert_eq!(
        *modifiers.lock().unwrap(),
        vec![
            (NativeModifier::Shift, Transition::Down),
            (NativeModifier::Shift, Transition::Up),
            (NativeModifier::Shift, Transition::Up),
            (NativeModifier::Shift, Transition::Down),
            (NativeModifier::Shift, Transition::Up),
        ]
    );
    assert_eq!(
        native
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, transition)| *transition == Transition::Down)
            .count(),
        2
    );
}

#[test]
fn native_chord_sink_never_releases_a_physical_modifier() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    open_input_safety(&input);
    input.classify_native(NativeInputEvent {
        input: NativeInput::Modifier(NativeModifier::Shift),
        transition: Transition::Down,
        origin: Origin::Real,
    });
    let backend = MockBackend::new();
    let modifiers = Arc::clone(&backend.synthesized_modifiers);
    let mut sink = RealSink::new(backend, input.weave_gates());
    sink.begin_sequence();
    let chord = NativeChord {
        primary: NativeControl::Mouse(MouseControl::Button4),
        modifiers: ModifierSet::SHIFT,
    };
    sink.emit(InputOp::Chord(chord, Transition::Down));
    input.set_menu_gated(true);
    sink.wait(20);
    assert!(modifiers.lock().unwrap().is_empty());
    assert_eq!(input.physical_modifiers(), ModifierSet::SHIFT);
}

#[test]
fn binding_replacement_cancels_and_releases_a_held_native_primary() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    open_input_safety(&input);
    let backend = MockBackend::new();
    let native = Arc::clone(&backend.synthesized_native);
    let mut sink = RealSink::new(backend, input.weave_gates());
    sink.begin_sequence();
    let attack = plan().attack.unwrap();
    sink.emit(InputOp::Chord(attack, Transition::Down));
    let mut changed = NativeBindingSet::new_unavailable();
    changed.set(NativeAction::Attack, NativeBindingState::Unbound);
    input.set_native_bindings(changed);
    sink.wait(20);
    assert_eq!(
        *native.lock().unwrap(),
        vec![
            (attack.primary, Transition::Down),
            (attack.primary, Transition::Up),
        ]
    );
}

#[test]
fn real_sink_stops_new_presses_but_releases_held_input_when_life_gate_closes() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let backend = MockBackend::new();
    let captured = backend.synthesized.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());

    open_input_safety(&input);
    sink.begin_sequence();
    sink.emit(InputOp::Key(Key::Digit1, Transition::Down));
    input.set_life_gated(true);
    sink.emit(InputOp::Key(Key::Digit2, Transition::Down));
    input.set_life_gated(false);
    sink.emit(InputOp::Key(Key::Digit3, Transition::Down));
    sink.emit(InputOp::Key(Key::Digit2, Transition::Up));
    sink.emit(InputOp::Key(Key::Digit1, Transition::Up));

    assert_eq!(
        *captured.lock().unwrap(),
        vec![
            (Key::Digit1, Transition::Down),
            (Key::Digit1, Transition::Up)
        ]
    );

    sink.begin_sequence();
    sink.emit(InputOp::Key(Key::Digit3, Transition::Down));
    assert_eq!(
        captured.lock().unwrap().last(),
        Some(&(Key::Digit3, Transition::Down)),
        "only a newly validated sequence may clear the cancellation latch"
    );
}

#[test]
fn real_sink_stops_new_presses_but_releases_held_input_when_roll_gate_closes() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let backend = MockBackend::new();
    let captured = backend.synthesized.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());
    open_input_safety(&input);
    sink.begin_sequence();
    sink.emit(InputOp::Key(Key::Digit1, Transition::Down));
    input.set_roll_gated(true);
    sink.emit(InputOp::Key(Key::Digit2, Transition::Down));
    sink.emit(InputOp::Key(Key::Digit1, Transition::Up));
    assert_eq!(
        *captured.lock().unwrap(),
        vec![
            (Key::Digit1, Transition::Down),
            (Key::Digit1, Transition::Up)
        ]
    );
}

#[test]
fn real_sink_releases_held_input_when_travel_gate_closes() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    open_input_safety(&input);
    let backend = MockBackend::new();
    let captured = backend.synthesized.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());
    sink.begin_sequence();
    sink.emit(InputOp::Key(Key::Digit1, Transition::Down));
    input.set_travel_gated(true);
    sink.emit(InputOp::Key(Key::Digit2, Transition::Down));
    sink.emit(InputOp::Key(Key::Digit1, Transition::Up));
    assert_eq!(
        *captured.lock().unwrap(),
        vec![
            (Key::Digit1, Transition::Down),
            (Key::Digit1, Transition::Up)
        ]
    );
}

#[test]
fn real_sink_observes_roll_gate_closure_during_a_wait() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let input = Arc::new(input);
    let backend = MockBackend::new();
    let captured_keys = backend.synthesized.clone();
    let captured_mouse = backend.synthesized_mouse.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());
    open_input_safety(&input);
    sink.begin_sequence();
    sink.emit(InputOp::Mouse(
        eso_weave::input::MouseButton::Primary,
        Transition::Down,
    ));

    let closer = Arc::clone(&input);
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(20));
        closer.set_roll_gated(true);
    });
    let started = Instant::now();
    sink.wait(500);
    let elapsed = started.elapsed();
    closer.join().unwrap();

    sink.emit(InputOp::Key(Key::Digit1, Transition::Down));
    sink.emit(InputOp::Mouse(
        eso_weave::input::MouseButton::Primary,
        Transition::Up,
    ));
    assert!(elapsed < Duration::from_millis(400));
    assert!(captured_keys.lock().unwrap().is_empty());
    assert_eq!(
        *captured_mouse.lock().unwrap(),
        vec![
            (eso_weave::input::MouseButton::Primary, Transition::Down),
            (eso_weave::input::MouseButton::Primary, Transition::Up),
        ]
    );
}

#[test]
fn a_gate_cancelled_sequence_does_not_consume_global_cooldown() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let backend = MockBackend::new();
    let captured = backend.synthesized_native.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.set_life(LifeState::Alive);
    engine.set_roll_dodge(RollDodgeState::Inactive);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    input.set_menu_gated(false);
    engine.set_world(WorldState::Active);
    engine.set_travel(TravelState::Inactive);

    engine.handle(Action::Skill1, plan(), &mut sink);
    assert!(captured.lock().unwrap().is_empty());

    input.set_roll_gated(false);
    engine.handle(Action::Skill1, plan(), &mut sink);
    assert!(
        !captured.lock().unwrap().is_empty(),
        "a cancelled no-output sequence must not reject the first recovered action"
    );
}

#[test]
fn s060_transient_suspend_closure_cancels_an_admitted_sequence() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let input = Arc::new(input);
    input.set_game_active(true);
    input.set_focused(true);
    open_input_safety(&input);
    let backend = MockBackend::new();
    let captured = backend.synthesized.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());
    let admitted = input.authorization_epoch();
    sink.set_admitted_epoch(admitted);
    sink.begin_sequence();

    let closer = Arc::clone(&input);
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(20));
        closer.set_suspended(true);
        closer.set_suspended(false);
    });
    sink.wait(500);
    closer.join().unwrap();
    sink.emit(InputOp::Key(Key::Digit1, Transition::Down));

    assert!(captured.lock().unwrap().is_empty());
}

#[test]
fn s060_focus_closure_stops_new_presses_but_releases_held_output() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    open_input_safety(&input);
    let backend = MockBackend::new();
    let captured_keys = backend.synthesized.clone();
    let captured_mouse = backend.synthesized_mouse.clone();
    let mut sink = RealSink::new(backend, input.weave_gates());
    sink.set_admitted_epoch(input.authorization_epoch());
    sink.begin_sequence();
    sink.emit(InputOp::Mouse(
        eso_weave::input::MouseButton::Primary,
        Transition::Down,
    ));

    input.set_focused(false);
    sink.emit(InputOp::Key(Key::Digit1, Transition::Down));
    sink.emit(InputOp::Mouse(
        eso_weave::input::MouseButton::Primary,
        Transition::Up,
    ));

    assert!(captured_keys.lock().unwrap().is_empty());
    assert_eq!(
        *captured_mouse.lock().unwrap(),
        vec![
            (eso_weave::input::MouseButton::Primary, Transition::Down),
            (eso_weave::input::MouseButton::Primary, Transition::Up),
        ]
    );
}

#[test]
fn s060_gate_closure_cancels_each_weave_shape_and_releases_held_output() {
    for weave_type in [
        WeaveType::LightAttack,
        WeaveType::HeavyAttack,
        WeaveType::BashAttack,
        WeaveType::BlockCasting,
    ] {
        let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
        let input = Arc::new(input);
        open_input_safety(&input);
        let backend = MockBackend::new();
        let captured_keys = backend.synthesized.clone();
        let captured_mouse = backend.synthesized_mouse.clone();
        let captured_native = backend.synthesized_native.clone();
        let backend = GateClosingBackend {
            inner: backend,
            input: Arc::clone(&input),
            closed: AtomicBool::new(false),
        };
        let mut sink = RealSink::new(backend, input.weave_gates());
        sink.set_admitted_epoch(input.authorization_epoch());

        let mut config = WeaveConfig::default();
        config.slots[0].weave_type = weave_type;
        config.timing.d_weave = 50;
        config.timing.d_heavy = 50;
        config.timing.d_bash = 50;
        let mut engine = WeaveEngine::new(config);
        open_weave_safety(&mut engine);
        engine.handle(Action::Skill1, plan(), &mut sink);

        let keys = captured_keys.lock().unwrap().clone();
        let mouse = captured_mouse.lock().unwrap().clone();
        let native = captured_native.lock().unwrap().clone();
        assert!(mouse.is_empty());
        match weave_type {
            WeaveType::LightAttack | WeaveType::HeavyAttack | WeaveType::BashAttack => {
                assert!(
                    keys.is_empty(),
                    "{weave_type:?} started a key after closure"
                );
                assert_eq!(
                    native,
                    vec![
                        (plan().attack.unwrap().primary, Transition::Down),
                        (plan().attack.unwrap().primary, Transition::Up),
                    ],
                    "{weave_type:?} must release only output already held"
                );
            }
            WeaveType::BlockCasting => {
                assert!(keys.is_empty(), "block casting started a key after closure");
                assert_eq!(
                    native,
                    vec![
                        (plan().block.unwrap().primary, Transition::Down),
                        (plan().block.unwrap().primary, Transition::Up),
                    ],
                    "block casting must release its pre-closure hold"
                );
            }
        }
    }
}

#[test]
fn clearing_game_observations_restores_every_dormant_value() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.set_weapon_bar(WeaponBarSignal {
        bar: ActiveBar::Front,
        front: WeaponClass::Bow,
        back: WeaponClass::DualWield,
    });
    engine.set_combat(CombatSignal::InCombat);
    engine.set_movement(MovementSignal::Mounted);
    engine.set_menu(MenuSurface::Inventory);
    engine.set_resources(ResourceSet {
        health: ResourceLevel::Percent(50),
        stamina: ResourceLevel::Percent(40),
        magicka: ResourceLevel::Percent(30),
    });
    engine.set_ultimate(UltimateTelemetry {
        current: UltimateValue::Points(500),
        maximum: UltimateValue::Points(500),
        front_cost: UltimateValue::Points(200),
        back_cost: UltimateValue::Points(125),
    });
    engine.set_quickslot(QuickslotState {
        classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        cooldown: SlotCooldown::Ready,
        item_id: Some(42),
    });
    engine.clear_game_observations();
    assert_eq!(engine.active_bar(), ActiveBar::Unknown);
    assert_eq!(
        engine.weapon_classes(),
        (WeaponClass::Unknown, WeaponClass::Unknown)
    );
    assert_eq!(engine.combat(), CombatSignal::Unknown);
    assert_eq!(engine.movement(), MovementSignal::Unknown);
    assert_eq!(engine.menu(), MenuSurface::None);
    assert_eq!(engine.resources(), ResourceSet::new_unknown());
    assert_eq!(engine.ultimate(), UltimateTelemetry::new_unknown());
    assert_eq!(engine.cooldowns(), CooldownSet::new_unknown());
    assert_eq!(engine.quickslot(), QuickslotState::new_unknown());
}

// US2: cooldown gating and action mapping.

#[test]
fn cooldown_gates_repeated_weaves() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    open_weave_safety(&mut engine);
    let mut sink = MockSink::new();

    sink.set_now(0);
    engine.handle(Action::Skill1, plan(), &mut sink);
    let after_first = sink.log.len();
    assert!(after_first > 0, "first weave should run");

    // Within the 500 ms cooldown: dropped.
    sink.set_now(100);
    engine.handle(Action::Skill1, plan(), &mut sink);
    assert_eq!(
        sink.log.len(),
        after_first,
        "request inside cooldown is dropped"
    );

    // After the cooldown: runs again.
    sink.set_now(600);
    engine.handle(Action::Skill1, plan(), &mut sink);
    assert!(sink.log.len() > after_first, "request after cooldown runs");
}

#[test]
fn queued_weave_requires_alive_and_is_not_replayed_after_recovery() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.set_world(WorldState::Active);
    engine.set_travel(TravelState::Inactive);
    engine.set_roll_dodge(RollDodgeState::Inactive);
    let mut sink = MockSink::new();
    for state in [
        LifeState::Unknown,
        LifeState::Dead,
        LifeState::Recovering(eso_weave::pixelbus::RecoveryPath::Ghost),
        LifeState::Recovering(eso_weave::pixelbus::RecoveryPath::WorldActivation),
        LifeState::Recovering(eso_weave::pixelbus::RecoveryPath::NoLoad),
    ] {
        engine.set_life(state);
        engine.handle(Action::Skill1, plan(), &mut sink);
    }
    assert!(sink.log.is_empty());

    engine.set_life(LifeState::Alive);
    engine.set_roll_dodge(RollDodgeState::Inactive);
    assert!(
        sink.log.is_empty(),
        "recovery must not replay queued actions"
    );
    engine.handle(Action::Skill1, plan(), &mut sink);
    assert!(!sink.log.is_empty(), "a fresh action may run once alive");
}

#[test]
fn queued_weave_requires_inactive_roll_and_is_not_replayed_after_recovery() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.set_life(LifeState::Alive);
    engine.set_world(WorldState::Active);
    engine.set_travel(TravelState::Inactive);
    let mut sink = MockSink::new();
    for state in [RollDodgeState::Unknown, RollDodgeState::Active] {
        engine.set_roll_dodge(state);
        engine.handle(Action::Skill1, plan(), &mut sink);
    }
    assert!(sink.log.is_empty());
    engine.set_roll_dodge(RollDodgeState::Inactive);
    assert!(sink.log.is_empty(), "recovery must not replay requests");
    engine.handle(Action::Skill1, plan(), &mut sink);
    assert!(!sink.log.is_empty());
}

#[test]
fn queued_weave_requires_safe_world_and_inactive_travel_without_replay() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.set_life(LifeState::Alive);
    engine.set_roll_dodge(RollDodgeState::Inactive);
    let mut sink = MockSink::new();
    for world in [WorldState::Unknown, WorldState::Transitioning] {
        engine.set_world(world);
        engine.set_travel(TravelState::Inactive);
        engine.handle(Action::Skill1, plan(), &mut sink);
    }
    engine.set_world(WorldState::Active);
    for travel in [TravelState::Unknown, TravelState::Pending] {
        engine.set_travel(travel);
        engine.handle(Action::Skill1, plan(), &mut sink);
    }
    assert!(sink.log.is_empty());
    engine.set_travel(TravelState::Inactive);
    assert!(
        sink.log.is_empty(),
        "safe recovery must not replay requests"
    );
    engine.handle(Action::Skill1, plan(), &mut sink);
    assert!(!sink.log.is_empty());
}

#[test]
fn toggle_actions_run_no_weave() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    let mut sink = MockSink::new();

    engine.handle(Action::ToggleSuspend, plan(), &mut sink);
    engine.handle(Action::ToggleFishing, plan(), &mut sink);
    assert!(sink.log.is_empty());
}

#[test]
fn each_skill_action_maps_to_a_slot() {
    let engine = WeaveEngine::new(WeaveConfig::default());
    assert_eq!(
        engine.slot_for_action(Action::Skill1).map(|s| s.index),
        Some(1)
    );
    assert_eq!(
        engine.slot_for_action(Action::Ultimate).map(|s| s.index),
        Some(6)
    );
    assert_eq!(
        engine.slot_for_action(Action::Synergy).map(|s| s.index),
        Some(7)
    );
    assert!(engine.slot_for_action(Action::ToggleSuspend).is_none());
}

// US3: inactive slots pass through via the input engine.

#[test]
fn inactive_slot_key_passes_through() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 16);
    input.set_game_active(true);
    input.set_focused(true);
    open_input_safety(&input);
    install_native(&input);

    // Default config: Ultimate (slot 6, key R) is inactive; Skill1 is active.
    let weave = WeaveEngine::new(WeaveConfig::default());
    weave.apply_activity(&input);

    assert_eq!(input.classify(down(Key::R)), Decision::Pass);
    assert_eq!(input.classify(down(Key::Digit1)), Decision::Suppress);
}

#[test]
fn activating_slot_restores_interception() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 16);
    input.set_game_active(true);
    input.set_focused(true);
    open_input_safety(&input);
    install_native(&input);

    let mut config = WeaveConfig::default();
    config.slots[5].active = true; // slot index 6 (Ultimate)
    let weave = WeaveEngine::new(config);
    weave.apply_activity(&input);

    assert_eq!(input.classify(down(Key::R)), Decision::Suppress);
}

// US4: persistence and timing fallback.

#[test]
fn config_round_trips_through_settings() {
    let dir = tempfile::tempdir().unwrap();

    let mut config = WeaveConfig::default();
    config.timing.d_weave = 77;
    config.slots[0].weave_type = WeaveType::HeavyAttack;
    config.slots[0].overrides.d_heavy = Some(1500);
    let engine = WeaveEngine::new(config);

    let mut settings = Settings::default();
    engine.store(&mut settings);
    config::save(dir.path(), &settings).unwrap();

    let loaded = config::load(dir.path());
    let mut restored = WeaveEngine::new(WeaveConfig::default());
    let notices = restored.load(&loaded.settings);

    assert!(notices.is_empty());
    assert_eq!(restored.config().timing.d_weave, 77);
    assert_eq!(
        restored.config().slots[0].weave_type,
        WeaveType::HeavyAttack
    );
    assert_eq!(restored.config().slots[0].overrides.d_heavy, Some(1500));
}

#[test]
fn out_of_range_timing_falls_back_with_notice() {
    let settings = Settings {
        timing: serde_json::json!({
            "global_cooldown": 10_000_000,
            "d_weave": 50,
            "d_heavy": 1000,
            "d_bash": 125
        }),
        ..Default::default()
    };

    let mut engine = WeaveEngine::new(WeaveConfig::default());
    let notices = engine.load(&settings);

    assert!(!notices.is_empty());
    assert_eq!(engine.config().timing.global_cooldown, 500);
}

#[test]
fn unknown_weave_type_falls_back_with_notice() {
    let settings = Settings {
        skills: serde_json::json!({
            "slot1": { "weave_type": "not_a_type", "active": true }
        }),
        ..Default::default()
    };

    let mut engine = WeaveEngine::new(WeaveConfig::default());
    let notices = engine.load(&settings);

    assert!(!notices.is_empty());
    // Falls back to the default weave type for slot 1.
    assert_eq!(engine.config().slots[0].weave_type, WeaveType::LightAttack);
}

// Slice 014: per-bar timing selection and weapon-class presets.

fn timing(global: u32, weave: u32, heavy: u32, bash: u32) -> TimingConfig {
    TimingConfig {
        global_cooldown: global,
        d_weave: weave,
        d_heavy: heavy,
        d_bash: bash,
    }
}

#[test]
fn effective_timing_selects_profile_by_active_bar() {
    let front = timing(500, 50, 640, 125);
    let back = timing(500, 50, 1360, 125);

    // Front and Unknown use the front profile; Back uses the back profile.
    let f = effective_timing(
        &front,
        &back,
        false,
        ActiveBar::Front,
        WeaponClass::Unknown,
        WeaponClass::Unknown,
    );
    assert_eq!(f.d_heavy, 640);
    let u = effective_timing(
        &front,
        &back,
        false,
        ActiveBar::Unknown,
        WeaponClass::Unknown,
        WeaponClass::Unknown,
    );
    assert_eq!(
        u.d_heavy, 640,
        "unknown bar falls back to the front profile"
    );
    let b = effective_timing(
        &front,
        &back,
        false,
        ActiveBar::Back,
        WeaponClass::Unknown,
        WeaponClass::Unknown,
    );
    assert_eq!(b.d_heavy, 1360);
}

#[test]
fn heavy_preset_orders_dual_wield_fastest() {
    let dw = heavy_preset(WeaponClass::DualWield).unwrap();
    let th = heavy_preset(WeaponClass::TwoHanded).unwrap();
    let staff = heavy_preset(WeaponClass::RestorationStaff).unwrap();
    let bow = heavy_preset(WeaponClass::Bow).unwrap();
    assert!(dw < th, "dual wield heavy is shorter than two handed");
    assert!(
        th < staff && th < bow,
        "two handed is shorter than staves and bow"
    );
    assert_eq!(heavy_preset(WeaponClass::Unknown), None);
}

#[test]
fn auto_timing_applies_preset_per_bar() {
    // Base profiles both use 900; auto derives d_heavy from each bar's class.
    let front = timing(500, 50, 900, 125);
    let back = timing(500, 50, 900, 125);

    // Front bar dual wield -> 640; back bar restoration staff -> 1360.
    let f = effective_timing(
        &front,
        &back,
        true,
        ActiveBar::Front,
        WeaponClass::DualWield,
        WeaponClass::RestorationStaff,
    );
    assert_eq!(f.d_heavy, 640);
    let b = effective_timing(
        &front,
        &back,
        true,
        ActiveBar::Back,
        WeaponClass::DualWield,
        WeaponClass::RestorationStaff,
    );
    assert_eq!(b.d_heavy, 1360);
    assert!(
        f.d_heavy < b.d_heavy,
        "the faster-heavy bar has the shorter delay"
    );

    // Auto off uses the manual profile unchanged.
    let manual = effective_timing(
        &front,
        &back,
        false,
        ActiveBar::Front,
        WeaponClass::DualWield,
        WeaponClass::RestorationStaff,
    );
    assert_eq!(manual.d_heavy, 900);
}

#[test]
fn set_weapon_bar_drives_current_timing() {
    let config = WeaveConfig {
        timing: timing(500, 50, 640, 125),
        timing_back: timing(500, 50, 1360, 125),
        ..Default::default()
    };
    let mut engine = WeaveEngine::new(config);

    // Default (unknown) bar uses the front profile.
    assert_eq!(engine.current_timing().d_heavy, 640);

    engine.set_weapon_bar(WeaponBarSignal {
        bar: ActiveBar::Back,
        front: WeaponClass::DualWield,
        back: WeaponClass::RestorationStaff,
    });
    assert_eq!(engine.active_bar(), ActiveBar::Back);
    assert_eq!(engine.current_timing().d_heavy, 1360);
}

#[test]
fn back_profile_and_auto_flag_round_trip() {
    let config = WeaveConfig {
        timing: timing(500, 50, 640, 100),
        timing_back: timing(600, 40, 1360, 150),
        auto_timing: true,
        ..Default::default()
    };
    let engine = WeaveEngine::new(config);

    let mut settings = Settings::default();
    engine.store(&mut settings);

    let mut loaded = WeaveEngine::new(WeaveConfig::default());
    let notices = loaded.load(&settings);
    assert!(notices.is_empty());
    assert_eq!(loaded.config().timing_back.d_heavy, 1360);
    assert_eq!(loaded.config().timing_back.global_cooldown, 600);
    assert!(loaded.config().auto_timing);
}

#[test]
fn old_config_without_back_defaults_to_front() {
    // A timing section from before slice 014 has only the front fields.
    let settings = Settings {
        timing: serde_json::json!({
            "global_cooldown": 500, "d_weave": 50, "d_heavy": 700, "d_bash": 125
        }),
        ..Default::default()
    };
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.load(&settings);
    assert_eq!(
        engine.config().timing_back.d_heavy,
        700,
        "back mirrors front when absent"
    );
    assert!(!engine.config().auto_timing);
}

// Slice 031 (FR-016): the combat observable is stored on the engine but nothing
// reads it. This is the boundary test that keeps that true.

#[test]
fn combat_state_changes_no_engine_behavior() {
    // The engine is driven through an identical action sequence for each combat
    // state, and every emitted input must match. If a later feature wires combat
    // into timing or gating, this fails and forces the change to be deliberate
    // rather than accidental.
    fn run(combat: CombatSignal) -> Vec<String> {
        let mut engine = WeaveEngine::new(WeaveConfig::default());
        open_weave_safety(&mut engine);
        let mut sink = MockSink::new();
        engine.set_combat(combat);
        engine.set_weapon_bar(WeaponBarSignal {
            bar: ActiveBar::Front,
            front: WeaponClass::DualWield,
            back: WeaponClass::Bow,
        });

        sink.set_now(0);
        engine.handle(Action::Skill1, plan(), &mut sink);
        sink.set_now(600);
        engine.handle(Action::Skill2, plan(), &mut sink);
        sink.set_now(1200);
        engine.handle(Action::Skill3, plan(), &mut sink);

        sink.log.iter().map(|op| format!("{op:?}")).collect()
    }

    let unknown = run(CombatSignal::Unknown);
    assert!(!unknown.is_empty(), "the sequence must actually emit input");
    assert_eq!(run(CombatSignal::InCombat), unknown);
    assert_eq!(run(CombatSignal::OutOfCombat), unknown);
}

#[test]
fn combat_state_round_trips_through_the_engine() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    assert_eq!(engine.combat(), CombatSignal::Unknown);
    engine.set_combat(CombatSignal::InCombat);
    assert_eq!(engine.combat(), CombatSignal::InCombat);
    engine.set_combat(CombatSignal::Unknown);
    assert_eq!(engine.combat(), CombatSignal::Unknown);
}

// Slice 033 (FR-015): resources are stored on the engine but read by nothing.

#[test]
fn resource_levels_change_no_engine_behavior() {
    fn run(resources: ResourceSet) -> Vec<String> {
        let mut engine = WeaveEngine::new(WeaveConfig::default());
        open_weave_safety(&mut engine);
        let mut sink = MockSink::new();
        engine.set_resources(resources);

        sink.set_now(0);
        engine.handle(Action::Skill1, plan(), &mut sink);
        sink.set_now(600);
        engine.handle(Action::Skill2, plan(), &mut sink);

        sink.log.iter().map(|op| format!("{op:?}")).collect()
    }

    let unknown = run(ResourceSet::new_unknown());
    assert!(!unknown.is_empty(), "the sequence must actually emit input");

    // Including the case a future consumer would most want to act on: nearly dead.
    let critical = ResourceSet {
        health: ResourceLevel::Percent(3),
        stamina: ResourceLevel::Percent(0),
        magicka: ResourceLevel::Percent(0),
    };
    assert_eq!(run(critical), unknown);

    let full = ResourceSet {
        health: ResourceLevel::Percent(100),
        stamina: ResourceLevel::Percent(100),
        magicka: ResourceLevel::Percent(100),
    };
    assert_eq!(run(full), unknown);
}

#[test]
fn ultimate_values_change_no_engine_behavior() {
    fn run(ultimate: UltimateTelemetry) -> Vec<String> {
        let mut engine = WeaveEngine::new(WeaveConfig::default());
        open_weave_safety(&mut engine);
        engine.set_ultimate(ultimate);
        let mut sink = MockSink::new();
        sink.set_now(0);
        engine.handle(Action::Skill1, plan(), &mut sink);
        sink.log.iter().map(|op| format!("{op:?}")).collect()
    }
    let baseline = run(UltimateTelemetry::new_unknown());
    assert!(!baseline.is_empty());
    assert_eq!(
        run(UltimateTelemetry {
            current: UltimateValue::Points(500),
            maximum: UltimateValue::Points(500),
            front_cost: UltimateValue::Points(1),
            back_cost: UltimateValue::Points(500),
        }),
        baseline
    );
}

// Slice 038 (FR-024): the quickslot observable is stored on the engine and read by
// nothing.
//
// This boundary matters more than the ones above it. The feature that consumes
// this observable acts by synthesizing a keypress, which puts it on a constitution
// NON-NEGOTIABLE surface. Wiring it up must break a test rather than slip through,
// so the cases below deliberately include the exact state a consumer would act on:
// a potion, off cooldown, ready to drink.

#[test]
fn quickslot_state_changes_no_engine_behavior() {
    fn run(quickslot: QuickslotState) -> Vec<String> {
        let mut engine = WeaveEngine::new(WeaveConfig::default());
        open_weave_safety(&mut engine);
        let mut sink = MockSink::new();
        engine.set_quickslot(quickslot);

        sink.set_now(0);
        engine.handle(Action::Skill1, plan(), &mut sink);
        sink.set_now(600);
        engine.handle(Action::Skill2, plan(), &mut sink);

        sink.log.iter().map(|op| format!("{op:?}")).collect()
    }

    let unknown = run(QuickslotState::new_unknown());
    assert!(!unknown.is_empty(), "the sequence must actually emit input");

    // The case a future consumer exists to act on: a potion, ready now.
    assert_eq!(
        run(QuickslotState {
            classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
            cooldown: SlotCooldown::Ready,
            item_id: Some(0x12_3456),
        }),
        unknown
    );
    // And one still cooling down, which is the case it must NOT act on.
    assert_eq!(
        run(QuickslotState {
            classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
            cooldown: SlotCooldown::RemainingMs(4000),
            item_id: Some(0x12_3456),
        }),
        unknown
    );
    // A potion whose identity could not be read in full.
    assert_eq!(
        run(QuickslotState {
            classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
            cooldown: SlotCooldown::Ready,
            item_id: None,
        }),
        unknown
    );
}

#[test]
fn quickslot_state_round_trips_through_the_engine() {
    let mut engine = WeaveEngine::new(WeaveConfig::default());
    assert_eq!(engine.quickslot(), QuickslotState::new_unknown());
    let ready = QuickslotState {
        classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        cooldown: SlotCooldown::Ready,
        item_id: Some(42),
    };
    engine.set_quickslot(ready);
    assert_eq!(engine.quickslot(), ready);
    assert!(engine.quickslot().is_potion());
    engine.set_quickslot(QuickslotState::new_unknown());
    assert!(!engine.quickslot().is_potion());
}
