use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct State(u8);

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct Letter(u8);


#[derive(Debug, Clone, Copy)]
pub struct Position {
    x: f32,
    y: f32,
}

/// Finite Automata
#[derive(Clone, Debug, Default)]
pub struct Automata {
    initials: HashSet<State>,
    transitions: HashMap<(State, Letter), Vec<State>>,
    finals: HashSet<State>,
}

impl From<(&[u8], &[u8], &[u8])> for Automata {
    fn from(args: (&[u8], &[u8], &[u8])) -> Self {
        let (init, transi, fin) = args;
        let mut automata = Automata::new();
        for node in init.iter() {
            automata.add_init(State(*node));
        }
        for node in fin.iter() {
            automata.add_final(State(*node));
        }
        for nodes in transi.chunks(3) {
            let s = *match nodes.get(0) {
                Some(i) => i,
                None => break,
            };
            let l = *match nodes.get(1) {
                Some(i) => i,
                None => break,
            };
            let d = *match nodes.get(2) {
                Some(i) => i,
                None => break,
            };
            automata.add_transition(State(s), Letter(l), State(d));
        }
        todo!()
    }
}

impl Into<Vec<u8>> for Automata {
    fn into(self) -> Vec<u8> {
        todo!()
    }
}

impl Automata {
    pub fn basic() -> Self {
        // Automata build from scratch
        Self {
            initials: HashSet::from([State(0)]),
            transitions: HashMap::from([
                ((State(0), Letter(1)), vec![State(1)]),
                ((State(0), Letter(1)), vec![State(0)]),
                ((State(1), Letter(1)), vec![State(2)]),
            ]),
            finals: HashSet::from([State(2)]),
        }
    }
}

impl Automata {
    pub fn new() -> Self {
        Self {
            initials: HashSet::new(),
            transitions: HashMap::new(),
            finals: HashSet::new(),
        }
    }

    pub fn add_init(&mut self, s: State) {
        self.initials.insert(s);
    }
    pub fn add_final(&mut self, s: State) {
        self.finals.insert(s);
    }

    pub fn add_transition(&mut self, s: State, l: Letter, d: State) {
        match self.transitions.get(&(s, l)) {
            Some(v) => {
                let mut v = v.clone();
                v.push(d);
                self.transitions.insert((s, l), v);
            }
            None => {
                self.transitions.insert((s, l), vec![d]);
            }
        };
    }

    pub fn inverse(&mut self) {}

    pub fn is_deterministic(&self) -> bool {
        todo!()
    }

    pub fn delta(&self, l: Letter, s: State) -> State {
        todo!()
    }

    pub fn delta_star(&self, path: Vec<Letter>) -> State {
        todo!()
    }

    pub fn minimize(&mut self) {
        todo!()
    }

    pub fn compute_positions(&mut self) -> Vec<Position> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn create_basic_automata() {
        assert!(false);
    }
}
