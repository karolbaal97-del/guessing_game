//use std::cmp::Ordering;
//use std::io;

//use rand::Rng;

//fn main(){
//    println!("Guess the number!");
//    let secret_number: u32 = rand::thread_rng().gen_range(1..=100);
//    println!("The secret number is: {secret_number}");
//    loop{
//    println!("Please input your guess.");
//
//    let mut guess = String::new();
//
//    io::stdin()
//        .read_line(&mut guess)
//        .expect("Failed to read line");
//    
//    let guess: u32 = match guess.trim().parse() {
//        Ok(num) => num,
//        Err(_) => continue,
//    };
//    match guess.cmp(&secret_number){
//        Ordering::Less => println!("Too small"),
//        Ordering::Greater => println!("Too big"),
//        Ordering::Equal => {println!("You win!!!");
//        break;
//        }}
//    }
//} 
use eframe::egui;
use rand::Rng;
use std::cmp::Ordering;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Guess the Number",
        options,
        Box::new(|_cc| Ok(Box::new(GuessApp::new()))),
    )
}

struct GuessApp {
    secret_number: u32,
    guess_input: String,
    message: String,
}

impl GuessApp {
    fn new() -> Self {
        Self {
            secret_number: rand::thread_rng().gen_range(1..=100),
            guess_input: String::new(),
            message: String::from("Введите число от 1 до 100"),
        }
    }

    fn new_game(&mut self) {
        self.secret_number = rand::thread_rng().gen_range(1..=100);
        self.guess_input.clear();
        self.message = String::from("Новая игра началась!");
    }
}

impl eframe::App for GuessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Угадай число");

            ui.label(&self.message);

            ui.horizontal(|ui| {
                ui.label("Ваше число:");

                ui.text_edit_singleline(&mut self.guess_input);
            });

            if ui.button("Проверить").clicked() {
                match self.guess_input.trim().parse::<u32>() {
                    Ok(guess) => {
                        match guess.cmp(&self.secret_number) {
                            Ordering::Less => {
                                self.message =
                                    String::from("Слишком маленькое число!");
                            }
                            Ordering::Greater => {
                                self.message =
                                    String::from("Слишком большое число!");
                            }
                            Ordering::Equal => {
                                self.message =
                                    String::from("Поздравляем! Вы выиграли!");
                            }
                        }
                    }
                    Err(_) => {
                        self.message =
                            String::from("Введите корректное число!");
                    }
                }
            }

            if ui.button("Новая игра").clicked() {
                self.new_game();
            }
        });
    }
}