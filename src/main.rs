use crate::solutions::*;
use std::env;
use std::process::exit;

mod solutions {
    pub mod eight;
    pub mod eighteen;
    pub mod eleven;
    pub mod fifteen;
    pub mod five;
    pub mod four;
    pub mod fourteen;
    pub mod nine;
    pub mod nineteen;
    pub mod one;
    pub mod seven;
    pub mod seventeen;
    pub mod six;
    pub mod sixteen;
    pub mod ten;
    pub mod thirteen;
    pub mod three;
    pub mod twelve;
    pub mod twenty;
    pub mod two;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        println!("No day specified, computing all solutions:");
        compute_all_solutions();
        exit(0)
    }

    match args.get(1) {
        Some(arg) => match arg.as_str() {
            "1" => one::solve(),
            "2" => two::solve(),
            "3" => three::solve(),
            "4" => four::solve(),
            "5" => five::solve(),
            "6" => six::solve(),
            "7" => seven::solve(),
            "8" => eight::solve(),
            "9" => nine::solve(),
            "10" => ten::solve(),
            "11" => eleven::solve(),
            "12" => twelve::solve(),
            "13" => thirteen::solve(),
            "14" => fourteen::solve(),
            "15" => fifteen::solve(),
            "16" => sixteen::solve(),
            "17" => seventeen::solve(),
            "18" => eighteen::solve(),
            "19" => nineteen::solve(),
            "20" => twenty::solve(),
            _ => println!("solution for {arg} doesn't exits"),
        },
        None => println! {"missing argument"},
    };
}

fn compute_all_solutions() {
    one::solve();
    two::solve();
    three::solve();
    four::solve();
    five::solve();
    six::solve();
    seven::solve();
    eight::solve();
    nine::solve();
    ten::solve();
    eleven::solve();
    twelve::solve();
    thirteen::solve();
    fourteen::solve();
    fifteen::solve();
    sixteen::solve();
    seventeen::solve();
    eighteen::solve();
    nineteen::solve();
    twenty::solve();
}
