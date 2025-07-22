use std::io;

fn main() {
    
    println!("Temperature Calculator");
    loop {
    println!("Please input your temperature.");
    let mut temp = String::new();

    io::stdin()
        .read_line(&mut temp)
        .expect("Failed to read line");
         let temp: i32 = match temp.trim().parse() {
             Ok(num) => num,
             Err(_) => continue,  
         };

    let f = ctf (temp);
   println!("{temp} C in fahrenheit is {f}");
    break;
          }
fn ctf(f: i32) -> i32 {
    //grab the original input and do logic
   let i:i32 = f * 9/5;
    i + 32
    
}

}