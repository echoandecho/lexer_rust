const SIGMA: usize = 130; // 按 ASCII 取 0..=129
const EPS: char = '@';    // ε 转换记号
const ACCEPT: char = 'Z'; // 接受态记号

struct NFA {
    trans: Vec<Vec<Vec<char>>>, 
    vn: Vec<char>,              // 非终结符集合
    vt: Vec<char>,              // 终结符集合
    start: Option<char>,
}
fn main() {
    println!("Hello, world!");
}