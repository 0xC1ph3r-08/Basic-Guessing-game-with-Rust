use std::io;
use rand::Rng ;
use std::cmp::Ordering;
fn main() {

   println!("guess the number\n"); 
   let secret_number = rand::thread_rng().gen_range(1..=100);

   loop {
      
   print!("please input your guess\n"); 

   let mut guess = String::new();

   io::stdin ()
   .read_line(&mut guess)
   .expect("failed to readline");

   let guess: u32 = match guess.trim().parse() {
      Ok(num) => num ,
      Err(_) => continue,
   };

    println!("You guessed: {guess}");
    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!\n------------------------------------------------------"),
        Ordering::Greater => println!("Too big!\n------------------------------------------------------"),
        Ordering::Equal => {
         println!("You win!\n------------------------------------------------------");
         break;
        }
    }
   }
   }