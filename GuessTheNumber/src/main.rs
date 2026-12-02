// @author: YuZhangWang
// @date: 2022-05-30 21:28:14
// @link: https://yuzhang.wang/

use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Hello, world!");
    let secret_number = rand::thread_rng().gen_range(1,101);
    println!("The sceret number is :{}", secret_number);
    loop{
        println!("Please input your guess:");
        let mut guess: String = String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read line");
        let guess:u32 = guess.trim().parse().expect("Please type a number");
        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less=>println!("Too samll!"),
            Ordering::Greater=>println!("Too big!"),
            Ordering::Equal=>{
                println!("You win!");
                break;
            },
        }
    }
}