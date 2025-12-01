use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Timestamp {
  date: (u16, u8, u8),
  time: (u8, u8),
}

impl Timestamp {
  fn parse(input: &str) -> Self {
    Self {
      date: (
        input[0..4].parse().unwrap(),
        input[5..7].parse().unwrap(),
        input[8..10].parse().unwrap(),
      ),
      time: (
        input[11..13].parse().unwrap(),
        input[14..16].parse().unwrap(),
      ),
    }
  }

  fn minute(&self) -> u8 {
    self.time.1
  }
}

enum EventKind {
  BeginShift(u32),
  FallAsleep,
  WakeUp,
}

impl EventKind {
  fn parse(input: &str) -> Self {
    match input.as_bytes()[0] {
      b'G' => {
        let after_hash = &input[7..];
        let id_end = after_hash.bytes().position(|ch| ch == b' ').unwrap();
        let id = after_hash[..id_end].parse().unwrap();
        Self::BeginShift(id)
      }
      b'f' => Self::FallAsleep,
      b'w' => Self::WakeUp,
      _ => unreachable!(),
    }
  }
}

struct Event {
  when: Timestamp,
  kind: EventKind,
}

impl Event {
  fn parse(line: &str) -> Self {
    Self {
      when: Timestamp::parse(&line[1..17]),
      kind: EventKind::parse(&line[19..]),
    }
  }
}

struct SleepFreqs([u32; 60]);

impl SleepFreqs {
  fn total_asleep(&self) -> u32 {
    self.0.iter().sum()
  }

  fn sleepiest_min(&self) -> (usize, u32) {
    self
      .0
      .iter()
      .copied()
      .enumerate()
      .max_by_key(|(_, t)| *t)
      .unwrap()
  }
}

impl Default for SleepFreqs {
  fn default() -> Self {
    Self([0; 60])
  }
}

fn read_log(input: &str) -> Vec<Event> {
  let mut events = input.lines().map(Event::parse).collect::<Vec<_>>();
  events.sort_by_key(|e| e.when);
  events
}

fn sleep_freqs(input: &str) -> HashMap<u32, SleepFreqs> {
  let mut guards: HashMap<_, SleepFreqs> = HashMap::new();
  let mut cur_id = u32::MAX;
  let mut sleep_start = 0;
  for event in read_log(input) {
    match event.kind {
      EventKind::BeginShift(new_id) => cur_id = new_id,
      EventKind::FallAsleep => sleep_start = event.when.minute(),
      EventKind::WakeUp => {
        let sleep_end = event.when.minute();
        let freqs = guards.entry(cur_id).or_default();
        for m in sleep_start..sleep_end {
          freqs.0[m as usize] += 1;
        }
      }
    }
  }
  guards
}

pub fn part_one(input: &str) -> u32 {
  let guards = sleep_freqs(input);
  let (sleepiest_id, sleepiest) = guards
    .into_iter()
    .max_by_key(|(_, g)| g.total_asleep())
    .unwrap();
  sleepiest_id * sleepiest.sleepiest_min().0 as u32
}

pub fn part_two(input: &str) -> u32 {
  let guards = sleep_freqs(input);
  let (id, minute) = guards
    .iter()
    .map(|(id, freqs)| (id, freqs.sleepiest_min()))
    .max_by_key(|(_, (_, freq))| *freq)
    .map(|(id, (min, _))| (id, min))
    .unwrap();
  id * minute as u32
}

#[test]
fn example() {
  let input = "[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up";
  assert_eq!(part_one(input), 10 * 24);
  assert_eq!(part_two(input), 99 * 45);
}
