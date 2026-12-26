//! What a figure must never show, measured on many people: a part that shows through what lies over it, two solid parts in
//! one place, a thing that floats, legs that bend as no legs do, a tool that misses what it strikes.
//!
//! These are the measures of the mock-up in JavaScript, with its people, moments and thresholds (`check.mjs`), so that the
//! numbers of the two can be laid side by side. Pictures are looked at from all sides, with every action, so the tests
//! are built with optimization (`Cargo.toml`).
mod bodies;
mod crowd;
mod cuts;
mod faces;
mod floating;
mod hair;
mod hats;
mod heads;
mod looks;
mod moves;
mod moving;
mod resting;
mod serving;
mod whiskers;

use super::actor::Action;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

/// How many people are looked at.
const PEOPLE: u32 = 24;

/// The actions of the mock-up, for the measures laid beside its own. `Serve` came later and is looked at in a check of
/// its own; among these it would shift which picture is taken of whom.
fn of_the_mock_up() -> impl Iterator<Item = Action> {
    Action::ALL.iter().copied().filter(|a| *a != Action::Serve)
}

/// How often a fault was found, how large it was at most, and where that was.
#[derive(Clone, Debug, Default, PartialEq)]
struct Fault {
    times: usize,
    most: f64,
    place: String,
}

/// All faults of one measure by name, and how many pictures were looked at.
#[derive(Clone, Debug, Default)]
struct Tally {
    pictures: usize,
    faults: BTreeMap<String, Fault>,
}
impl Tally {
    fn note(&mut self, what: String, much: f64, place: &str) {
        let fault = self.faults.entry(what).or_default();
        fault.times += 1;
        if much > fault.most || fault.place.is_empty() {
            (fault.most, fault.place) = (much, place.to_owned());
        }
    }
    fn take(&mut self, other: Tally) {
        self.pictures += other.pictures;
        for (what, new) in other.faults {
            let fault = self.faults.entry(what).or_default();
            fault.times += new.times;
            if new.most > fault.most || fault.place.is_empty() {
                (fault.most, fault.place) = (new.most, new.place);
            }
        }
    }
    /// Only the faults with this in their name.
    fn of(&self, name: &str) -> Tally {
        let mut some = self.clone();
        some.faults.retain(|what, _| what.contains(name));
        some
    }
    /// A line for each fault, for the message of a test.
    fn lines(&self) -> String {
        let line = |(what, f): (&String, &Fault)| {
            format!(
                "{} times, up to {:.4}: {what} ({})\n",
                f.times, f.most, f.place
            )
        };
        self.faults.iter().map(line).collect()
    }
    /// What is there beyond what is known: a fault with another name, more often or larger.
    fn beyond(&self, known: &[Known]) -> Vec<String> {
        let over = self.faults.iter().filter(|(what, f)| {
            let found = known.iter().find(|k| k.0 == what.as_str());
            found.is_none_or(|k| f.times > k.1 || f.most > k.2)
        });
        over.map(|(what, _)| what.clone()).collect()
    }
}

/// A fault that the mock-up has too: its name, how often it is found and how large it is at most.
type Known = (&'static str, usize, f64);

/// Looks at every person (the first is 1) on several threads and adds up what is found.
fn over_people(look: impl Fn(u32) -> Tally + Sync) -> Tally {
    let given = std::env::var("RUST_TEST_THREADS").ok();
    let threads = given
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| thread::available_parallelism().map_or(1, usize::from));
    let next = AtomicU32::new(1);
    let mut all = vec![Tally::default(); PEOPLE as usize];
    thread::scope(|scope| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let who = next.fetch_add(1, Ordering::Relaxed);
                if who > PEOPLE {
                    return mine;
                }
                mine.push((who, look(who)));
            }
        };
        let running: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        for one in running {
            for (who, tally) in one.join().expect("a look at a person ends") {
                all[who as usize - 1] = tally;
            }
        }
    });
    // in the order of the people, so that the same place is named each time
    let mut sum = Tally::default();
    all.into_iter().for_each(|tally| sum.take(tally));
    sum
}
