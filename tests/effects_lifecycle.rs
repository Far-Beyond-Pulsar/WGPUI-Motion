//! Effect combinators: Delay, Sequence, Forever, Repeated — lifecycle and
//! time-accounting contracts.

use std::time::Duration;

use wgpui_motion::prelude::*;

struct Stepper {
    ticks: u32,
    done_after: u32,
}

impl Stepper {
    fn new(done_after: u32) -> Self {
        Self {
            ticks: 0,
            done_after,
        }
    }
}

impl Effect for Stepper {
    fn tick(&mut self, _dt: Duration, _out: &mut ValueMap) -> Progress {
        self.ticks += 1;
        if self.ticks >= self.done_after {
            Progress::Done
        } else {
            Progress::Active
        }
    }

    fn reset(&mut self) {
        self.ticks = 0;
    }
}

#[test]
fn delay_leaks_no_time_to_inner_before_elapsing() {
    // The contract under test: while a delay is running, the inner effect
    // receives ZERO-duration ticks only; elapsed time must never leak in.
    let seen = std::rc::Rc::new(std::cell::Cell::new(Duration::ZERO));

    struct TimeProbe(std::rc::Rc<std::cell::Cell<Duration>>);
    impl Effect for TimeProbe {
        fn tick(&mut self, dt: Duration, _out: &mut ValueMap) -> Progress {
            self.0.set(self.0.get() + dt);
            Progress::Active
        }

        fn reset(&mut self) {}
    }

    let mut d = Delay::new(
        100.ms(),
        TimeProbe(seen.clone()),
    );
    let mut out = ValueMap::new();

    let _ = d.tick(60.ms(), &mut out);
    let _ = d.tick(40.ms(), &mut out);
    assert_eq!(
        seen.get(),
        Duration::ZERO,
        "time leaked into the effect before its delay elapsed"
    );

    // After the delay, all subsequent time flows through.
    let _ = d.tick(500.ms(), &mut out);
    assert_eq!(seen.get(), Duration::from_millis(500));
}

#[test]
fn sequence_runs_steps_in_order_and_resets_cleanly() {
    // Each step records its id then finishes. Chaining must execute them in
    // order within a single outer tick (zero-time pass-through), and reset
    // must allow a full replay.
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));

    struct Recorder(u32, std::rc::Rc<std::cell::RefCell<Vec<u32>>>);
    impl Effect for Recorder {
        fn tick(&mut self, _dt: Duration, _out: &mut ValueMap) -> Progress {
            self.1.borrow_mut().push(self.0);
            Progress::Done
        }

        fn reset(&mut self) {}
    }

    let mut out = ValueMap::new();
    let mut seq = Sequence::new(vec![
        Box::new(Recorder(1, log.clone())),
        Box::new(Recorder(2, log.clone())),
        Box::new(Recorder(3, log.clone())),
    ]);

    assert_eq!(seq.tick(16.ms(), &mut out), Progress::Done);
    assert_eq!(*log.borrow(), vec![1, 2, 3], "steps must run in order");

    seq.reset();
    log.borrow_mut().clear();
    let _ = seq.tick(16.ms(), &mut out);
    assert_eq!(*log.borrow(), vec![1, 2, 3], "reset must replay every step");
}

#[test]
fn sequence_of_instants_finishes_immediately() {
    let mut out = ValueMap::new();
    let mut seq =
        Sequence::new(vec![Box::new(Stepper::new(1)), Box::new(Stepper::new(1))]);
    assert_eq!(seq.tick(Duration::ZERO, &mut out), Progress::Done);
}

#[test]
fn repeated_finishes_after_n_cycles_and_stays_done() {
    let mut out = ValueMap::new();
    let mut r = Repeated::new(3, Stepper::new(2));

    // Cycle completion triggers an immediate zero-time restart inside the
    // same outer tick, so 3 cycles of a 2-call stepper complete within 6
    // outer ticks (fewer when zero-time ticks land on cycle boundaries).
    let mut outer_ticks = 0;
    while outer_ticks < 10 {
        outer_ticks += 1;
        if r.tick(16.ms(), &mut out) == Progress::Done {
            break;
        }
    }
    assert!(outer_ticks <= 6, "took {outer_ticks} outer ticks");
    assert_eq!(r.tick(16.ms(), &mut out), Progress::Done, "stays Done");
}

#[test]
fn forever_is_active_on_every_tick() {
    let mut out = ValueMap::new();
    let mut f = Forever::new(TimelineEffect::new(
        Timeline::new(50.ms())
            .curve(linear())
            .key(0.0, Params::new().opacity(0.))
            .key(1.0, Params::new().opacity(1.)),
    ));

    for i in 0..20 {
        assert_eq!(
            f.tick(25.ms(), &mut out),
            Progress::Active,
            "iteration {i}"
        );
    }

    // And it keeps producing wrapped values.
    let v = out.get(Scalar::Opacity).unwrap().amount;
    assert!((0.0..=1.0).contains(&v));
}

#[test]
fn boxed_effects_dispatch_transparently() {
    let mut out = ValueMap::new();
    let boxed: Box<dyn Effect> = Box::new(Delay::new(10.ms(), Stepper::new(5)));
    let mut boxed = boxed;
    assert_eq!(boxed.tick(5.ms(), &mut out), Progress::Active);
}
