fn main() {
    let mut times = 3;

    while times != 0 {
        for i in 0..times {
            print!("*");
        }
        times = times - 1;
        println!();
    }
}