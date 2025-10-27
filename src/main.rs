use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

const SIGMA: usize = 130;          // 按 ASCII 取 0..=129
const EPS: char = '@';             // ε 转换记号
const ACCEPT: char = 'Z';          // 接受态记号

fn idx(c: char) -> usize { c as usize }

#[derive(Default)]
struct NFA {
    trans: Vec<Vec<Vec<char>>>, // 130 x 130
    //trans[idx('A')][idx('a')] = vec!['B', 'C'];
    //状态A输入a,可以转移到状态B或C
    vn: Vec<char>,              // 非终结符集合,状态字符
    vt: Vec<char>,              // 终结符集合,输入字符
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

    fn has_vn(&self, c: char) -> bool { self.vn.iter().any(|&x| x == c) }
    fn has_vt(&self, c: char) -> bool { self.vt.iter().any(|&x| x == c) }

    fn add_vn(&mut self, c: char) {
        if !self.has_vn(c) { self.vn.push(c); }
    }
    fn add_vt(&mut self, c: char) {
        if !self.has_vt(c) { self.vt.push(c); }
    }

    fn add_edge(&mut self, from: char, on_input: char, to: char) {
        self.trans[idx(from)][idx(on_input)].push(to);
    }

    ///从lexer.txt读到产生式，构建NFA（A->aB/A->a；ε用@）
    fn load_from_file(&mut self, path: &str) -> io::Result<()> {
        let f = File::open(path)?;
        let reader = BufReader::new(f);
        let mut is_start_set = false;

        for line in reader.lines() {
            let line = line?;
            let s = line.trim();
            if s.is_empty() { continue; }
            //期待形如A->aB
            let arrow = s.find("->");
            if arrow.is_none() { continue; }
            let arrow = arrow.unwrap();

            let left_ch = s.chars().next().unwrap(); //左部单字符
            let right_str: String = s[arrow + 2..].chars().collect();
            if right_str.is_empty() { continue; }

            if !is_start_set {
                self.start = Some(left_ch);
                is_start_set = true;
            }
            self.add_vn(left_ch);

            let mut rchars = right_str.chars();
            let a = rchars.next().unwrap(); //右部首字符，终结符
            self.add_vt(a);

            if let Some(b) = rchars.next() {
                //A->aB
                self.add_edge(left_ch, a, b);
            } else {
                //A->a     Z是接受态
                self.add_edge(left_ch, a, ACCEPT);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Closure {
    clo: Vec<char>,                   // 状态集（已排序去重）
    end: bool,                        // 是否包含接受态Z
    nextclo: HashMap<char, usize>,    // 输入字符->下一个闭包索引
    is_add: bool,                     // 是否非空
}

impl Closure {
    fn sort_dedup(&mut self) {
        self.clo.sort_unstable();
        self.clo.dedup();
    }
    fn contains(&self, c: char) -> bool { self.clo.iter().any(|&x| x == c) }
}

struct Automaton {
    nfa: NFA,
    dfa: Vec<Closure>,
}

impl Automaton {
    fn new() -> Self {
        Self { nfa: NFA::new(), dfa: Vec::new() }
    }

    ///算ε闭包,用@边扩展
    fn epsilon_closure(&self, mut cl: Closure) -> Closure {
        let mut i = 0usize;
        while i < cl.clo.len() {
            let s = cl.clo[i];
            for &to in &self.nfa.trans[idx(s)][idx(EPS)] {
                if !cl.contains(to) {
                    cl.clo.push(to);
                }
            }
            i += 1;
        }
        cl.sort_dedup();
        cl
    }

    /// 在给定闭包上，按某个输入字符做一次move（不含ε扩展）
    fn move_on(&self, cl: &Closure, a: char) -> Closure {
        let mut nxt = Closure::default();
        for &s in &cl.clo {
            for &to in &self.nfa.trans[idx(s)][idx(a)] {
                if !nxt.contains(to) {
                    nxt.clo.push(to);
                    nxt.is_add = true;
                }
            }
        }
        nxt.sort_dedup();
        nxt
    }

    fn mark_end(mut cl: Closure) -> Closure {
        cl.end = cl.clo.iter().any(|&x| x == ACCEPT);
        cl
    }

    ///如果闭包已存在于集合，返回索引,否则None
    fn find_closure_index(&self, target: &Closure) -> Option<usize> {
        self.dfa.iter().position(|c| c.clo == target.clo)
    }

    //NFA->DFA，子集构造
    fn build_dfa(&mut self) {
        let start = self.nfa.start.expect("NFA start not set");
        let mut init = Closure::default();
        init.clo.push(start);
        init = self.epsilon_closure(init);
        init = Self::mark_end(init);
        self.dfa.push(init);

        //第一轮，生成所有状态
        let mut i = 0usize;
        while i < self.dfa.len() {
            let cur = self.dfa[i].clone();
            for &a in &self.nfa.vt {
                let mut nxt = self.move_on(&cur, a);
                nxt = self.epsilon_closure(nxt);
                nxt = Self::mark_end(nxt);
                if nxt.is_add && self.find_closure_index(&nxt).is_none() {
                    self.dfa.push(nxt);
                }
            }
            i += 1;
        }

        //第二轮，填充状态转移表
        for i in 0..self.dfa.len() {
            let cur = self.dfa[i].clone();
            for &a in &self.nfa.vt {
                let mut nxt = self.move_on(&cur, a);
                nxt = self.epsilon_closure(nxt);
                nxt = Self::mark_end(nxt);
                if let Some(j) = self.find_closure_index(&nxt) {
                    self.dfa[i].nextclo.insert(a, j);
                }
            }
        }
    }

    fn show_dfa(&self) {
        for (i, cl) in self.dfa.iter().enumerate() {
            print!("状态[{}]: ", i);
            for &s in &cl.clo { print!("{} ", s); }
            println!();
            for &a in &self.nfa.vt {
                if let Some(&to) = cl.nextclo.get(&a) {
                    println!("[{}] -{}-> [{}];", i, a, to);
                }
            }
            println!();
        }
    }

    //用DFA判断字符串是否被接受
    fn accepts(&self, s: &str) -> bool {
        if self.dfa.is_empty() { return false; }
        let mut state = 0usize; //初态索引为 0
        for ch in s.chars() {
            if let Some(&to) = self.dfa[state].nextclo.get(&ch) {
                state = to;
            } else {
                return false;
            }
        }
        self.dfa[state].end
    }
}

//读取配置文件
fn load_lines(path: &str) -> io::Result<Vec<String>> {
    let f = File::open(path)?;
    let rdr = BufReader::new(f);
    let mut out = Vec::new();
    for l in rdr.lines() {
        out.push(l?.trim().to_string());
    }
    Ok(out)
}

fn load_char_set_whitespace_split(path: &str) -> io::Result<HashSet<char>> {
    let f = File::open(path)?;
    let mut set = HashSet::new();
    let rdr = BufReader::new(f);
    for line in rdr.lines() {
        let line = line?;
        for tok in line.split_whitespace() {
            for ch in tok.chars() {
                //单字符集合，逐个字符加入
                set.insert(ch);
            }
        }
    }
    Ok(set)
}

fn is_keyword(val: &str) -> io::Result<bool> {
    let lines = load_lines("keywords.txt")?;
    Ok(lines.iter().any(|k| k == val))
}

fn is_delimiter(ch: char) -> io::Result<bool> {
    let set = load_char_set_whitespace_split("delimiters.txt")?;
    Ok(set.contains(&ch))
}

fn is_operator1(ch: char) -> io::Result<bool> {
    //operators.txt：单字符运算符集合
    let set = load_char_set_whitespace_split("operators.txt")?;
    Ok(set.contains(&ch))
}

fn is_operator(val: &str) -> io::Result<bool> {
    let lines = load_lines("operators.txt")?;
    //多字符版本，按每行一个运算符匹配
    Ok(lines.iter().any(|op| op == val))
}


//词法分析
fn is_ident_start(c: char) -> bool { c.is_ascii_alphabetic() || c == '_' }
fn is_space(c: char) -> bool { c == ' ' || c == '\t' }

fn lexer(auto: &Automaton) -> io::Result<()> {
    let f = File::open("text.txt")?;
    let rdr = BufReader::new(f);

    for (lineno, line) in rdr.lines().enumerate() {
        let line = line?;
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0usize;

        while i < chars.len() {
            // 数字
            if chars[i].is_ascii_digit() {
                let mut buf = String::new();
                buf.push(chars[i]);
                i += 1;
                while i < chars.len() && !is_space(chars[i]) {
                    buf.push(chars[i]);
                    i += 1;
                }
                if auto.accepts(&buf) {
                    println!("({:>2} , 常量   , {})", lineno + 1, buf);
                } else {
                    println!("({:>2} , error! , {})", lineno + 1, buf);
                }
            }
            // 标识符/关键字
            else if is_ident_start(chars[i]) {
                let mut buf = String::new();
                buf.push(chars[i]);
                i += 1;
                while i < chars.len() && !is_space(chars[i]) {
                    buf.push(chars[i]);
                    i += 1;
                }
                if is_keyword(&buf)? {
                    println!("({:>2} , 关键字 , {})", lineno + 1, buf);
                } else if auto.accepts(&buf) {
                    println!("({:>2} , 标识符 , {})", lineno + 1, buf);
                } else {
                    println!("({:>2} , error! , {})", lineno + 1, buf);
                }
            }

            // 可能还在同一位置（上述分支未触发的情况）
            if i >= chars.len() { break; }

            // 限定符
            if is_delimiter(chars[i])? {
                println!("({:>2} , 限定符 , {})", lineno + 1, chars[i]);
                i += 1;
            }
            // 运算符
            else if is_operator1(chars[i])? {
                let mut buf = String::new();
                buf.push(chars[i]);
                i += 1;
                while i < chars.len() && !is_space(chars[i]) {
                    buf.push(chars[i]);
                    i += 1;
                }
                if is_operator(&buf)? {
                    println!("({:>2} , 运算符 , {})", lineno + 1, buf);
                }
            }
            // 空白
            else if is_space(chars[i]) {
                i += 1;
            }
            // 非法字符
            else {
                println!("({:>2} , 非法字符 , {})", lineno + 1, chars[i]);
                i += 1;
            }
        }
    }
    Ok(())
}



fn main() -> io::Result<()> {
    let mut auto = Automaton::new();

    //构建NFA
    auto.nfa.load_from_file("lexer.txt")?;

    //NFA->DFA
    auto.build_dfa();

    //打印DFA
    auto.show_dfa();

    //词法分析
    lexer(&auto)?;

    Ok(())
}
