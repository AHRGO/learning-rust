const THREE_HOURS_IN_SECONDS: u32 = 60*60*3;

fn main() {
    let mut x = 5;
    println!("Value of x: {x}");
    x = 6;
    println!("Value of x: {x}");

    println!("The number of seconds in three hours is {THREE_HOURS_IN_SECONDS}");

    shadowing();
}

// tests with the shadowing property
fn shadowing() {
    let y = 5;
    println!("First Y declaration: {y}");

    let y = y + 1;
    println!("Second Y declaration: {y}");

    {
        let y = y * 2;
        println!("Third and scoped Y declaration: {y}");
    }

    println!("final Y value after scope: {y}");

}
