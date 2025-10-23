use std::collections::HashMap;

const SIGMA: usize = 130; // 按 ASCII 取 0..=129
const EPS: char = '@';    // ε 转换记号
const ACCEPT: char = 'Z'; // 接受态记号

fn idx(c: char) -> usize {
    c as usize
}

struct NFA {
    trans: Vec<Vec<Vec<char>>>, 
    vn: Vec<char>,              // 非终结符集合
    vt: Vec<char>,              // 终结符集合
    start: Option<char>,
}

impl NFA {
    fn new() -> Self {
        Self {
            trans: vec![vec![Vec::<char>::new(); SIGMA]; SIGMA],
            vn: Vec::new(),
            vt: Vec::new(),
            start: None,
        }
    }
}

#[derive(Clone, Default)]
struct Closure {
    clo: Vec<char>,                   // 状态集
    end: bool,                        // 是否包含接受态 Z
    nextclo: HashMap<char, usize>,    // on_input -> 下一个闭包索引
    is_add: bool,                     // 是否非空
}

struct Automaton {
    nfa: NFA,
    dfa: Vec<Closure>,
}

impl Automaton {
    fn new() -> Self {
        Self {
            nfa: NFA::new(),
            dfa: Vec::new(),
        }
    }

    //求ε闭包
    fn epsilon_closure(&self, state: char, visited: &mut Vec<bool>, res: &mut Vec<char>) {
        let i = idx(state);
        if visited[i] { return; }

        visited[i] = true;
        res.push(state);

        for &next in &self.nfa.trans[i][idx(EPS)] {
            self.epsilon_closure(next, visited, res);
        }
    }

    /// 求一个状态集合的ε闭包
    fn epsilon_closure_set(&self, states: &Vec<char>) -> Vec<char> {
        let mut visited = vec![false; SIGMA];
        let mut res = Vec::<char>::new();
        for &s in states {
            self.epsilon_closure(s, &mut visited, &mut res);
        }
        res.sort();
        res.dedup();
        res
    }

    ///构造DFA
    fn subset_construction(&mut self) {
        let start = self.nfa.start.unwrap();
        let start_closure = self.epsilon_closure_set(&vec![start]);

        self.dfa.push(Closure {
            clo: start_closure.clone(),
            end: start_closure.contains(&ACCEPT),
            nextclo: HashMap::new(),
            is_add: true,
        });

        let mut idx = 0;
        while idx < self.dfa.len() {
            let cur = self.dfa[idx].clo.clone();
            //对每个t算转移和闭包

            idx += 1;
        }
    }
}
