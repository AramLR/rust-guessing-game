extern crate colored;
extern crate rand;

use colored::Colorize;
use rand::Rng;
use std::cmp;
use std::io;

fn compare_guess(user_guess: u8, secret_number: u8) -> bool {
    match secret_number.cmp(&user_guess) {
        cmp::Ordering::Less => {
            println!("Too big!");
            return false;
        }
        cmp::Ordering::Greater => {
            println!("Too small!");
            return false;
        }
        cmp::Ordering::Equal => {
            println!("{}", "You win!".bright_yellow());
            return true;
        }
    }
}

fn get_max_lifes() -> (String, u8) {
    println!("Please choose a difficulty.");

    let difficulties_table = format!(
        "
+------------+-----------+
| Difficulty |   Lifes   |
+------------+-----------+
| {}   | Unlimited |
| {}       | 15        |
| Normal     | 10        |
| {}       | 5         |
| {}    | 3         |
+------------+-----------+
",
        "Practice".on_cyan().black(),
        "Easy".on_green().black(),
        "Hard".on_yellow().black(),
        "Extreme".on_red().black()
    );

    println!("{}", difficulties_table);

    loop {
        let mut difficulty_chosen = String::new();
        io::stdin()
            .read_line(&mut difficulty_chosen)
            .expect("An error occured, please try again");

        let difficulty_chosen = difficulty_chosen.to_lowercase();
        let difficulty_chosen = difficulty_chosen.trim();

        if difficulty_chosen == "practice" {
            return ("practice".on_blue().black().to_string(), 0); // 0 lifes will indicate the program that the user has unlimited lifes
        }

        if difficulty_chosen == "easy" {
            return ("easy".on_green().black().to_string(), 15);
        }

        if difficulty_chosen == "normal" {
            return (String::from("normal"), 9);
        }

        if difficulty_chosen == "hard" {
            return ("hard".on_yellow().black().to_string(), 5);
        }

        if difficulty_chosen == "extreme" {
            return ("extreme".on_red().black().to_string(), 3);
        }

        println!("That's not a valid difficulty");
    }
}

fn gen_number() -> u8 {
    println!("Generating number...");
    println!("Number generated. Hint: It is one of the first 100 numbers");
    let secret_number = rand::thread_rng().gen_range(1, 101);
    return secret_number;
}

fn main() {
    const VERSION: &str = "1.0";
    const GAME_NAME: &str = "Guess the Number";
    const SEPARATOR: &str = "==================================";

    let welcome_msg = format!("Welcome to {} v{}", GAME_NAME.cyan(), VERSION);

    println!("{}", SEPARATOR.red());
    println!("{}", welcome_msg);
    println!("{}", SEPARATOR.red());

    let (difficulty, max_lifes) = get_max_lifes();

    if max_lifes == 0 {
        println!(
            "You have chosen {} difficulty. You have unlimited lifes",
            difficulty
        );

        let secret_number = gen_number();

        loop {
            println!("{}", SEPARATOR.blue());
            println!("Please enter your guess: ");
            let mut guess = String::new();
            io::stdin()
                .read_line(&mut guess)
                .expect("An error ocurred. Please try again");

            let guess = match guess.trim().parse() {
                Ok(val) => val,
                Err(_) => {
                    println!("That's not a valid number. Try again");
                    continue;
                }
            };

            let result = compare_guess(guess, secret_number);

            if result {
                break;
            }
        }
    } else {
        println!(
            "You have chosen {} difficulty. You have {} lifes",
            difficulty, max_lifes
        );

        let secret_number = gen_number();

        for lifes_used in 1..max_lifes + 1 {
            let mut guess = String::new();

            println!("{}", SEPARATOR.blue());
            println!("Please, enter your guess.");

            match io::stdin().read_line(&mut guess) {
                Ok(val) => val,
                Err(_) => {
                    println!("An error ocurred. Please try again!");
                    continue;
                }
            };

            let guess: u8 = match guess.trim().parse() {
                Ok(val) => val,
                Err(_) => {
                    println!(
                        "That's not a valid number. Please note that introducing invalid values will also make you lose lfes."
                    );
                    continue;
                }
            };

            let result = compare_guess(guess, secret_number);

            if result {
                break;
            } else {
                let remaining_lifes = max_lifes - lifes_used;

                if remaining_lifes == 0 {
                    println!("{}", "Loos like you lost, try again!".red());
                    println!("The number was {}", secret_number);
                } else {
                    println!("Lifes remaining: {}", remaining_lifes);
                }
            }
        }
    }
}
