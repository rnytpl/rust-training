fn main() {
    let name = String::from("Ronay");
    let last_name = String::from("Topal");

    // with mut keyword we're giving the variable to be mutated in next lines of code
    let mut player_score = 51;
    player_score += 10;

    let _delta_time = 1.25;

    // variable_name: <T> -> first the variable name, followed by semi colon then the type
    // above signature defines the type of a variable
    let _delta_time:f32 = 1.25;
    let delta_time = 1.25f32;

    println!("Hello {name} {last_name}!\n");

    println!("Player score is {player_score} and delta_time is {_delta_time}\n");

    let total_points:u8 = 1+2+5;
    println!("Total points is: {total_points}\n");

    let color_in_hex = 0xFF00332;
    println!("Background color is {color_in_hex:x\n}");

    let dir_permission = 0o755;

    println!("Directory permission is {dir_permission:o}");
    println!("Directory permission is {dir_permission:o} / {dir_permission}\n");

    // let salary = 1_234_000_233;
    let gate_flag: u8 = 0b1010_0100;

    println!("Gate flag is {gate_flag:b} / {gate_flag}\n");

    let is_active = true;
    println!("Is active: {is_active}\n");

    let first_char = 'a';
    println!("First Char is {first_char}\n");

    // Tuple
    let config = (640, 480, String::from("Main Title"), false);
    println!("Config: {config:#?}\n");

    // {:?} - Debug trait for complex types
    // {:#?} - Debug trait prettified for complex types
    // accessing elements using Dot notation .?
    let width = config.0;
    let height = config.1;
    let (w,h) = (width, height);

    println!("The width is {width} \nthe height is {height}\n");

    let score: [u8;5] = [56,10,90,100,45];

}
