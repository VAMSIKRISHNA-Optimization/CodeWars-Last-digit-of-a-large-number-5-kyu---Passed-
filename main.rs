fn last_digit(str1: &str, str2: &str) -> i32
{
    if str2 == "0" { return 1; }
    match str1.chars().last().and_then(|c| c.to_digit(10)) // Converts '2' to 2 (u32)
                      .expect("No digit found")
    {
        0 => return 0 as i32,
        1 => return 1 as i32,
        2 => {
                let digits_2 = [2,4,8,6];
                let pow_last_digit = str2.chars().rev().take(2).collect::<String>()
                                     .chars().rev().collect::<String>()
                                     .parse().unwrap_or(0);
                let mut ind: usize = 0;
                if pow_last_digit % 4 == 0 { ind = 4; } else { ind = pow_last_digit%4;}
                return digits_2[ind- 1];
             }
        3 => {              
                let digits_3 = [3,9,7,1];
                let pow_last_digit = str2.chars().rev().take(2).collect::<String>()
                                     .chars().rev().collect::<String>()
                                     .parse().unwrap_or(0);
                let mut ind: usize = 0;
                if pow_last_digit % 4 == 0 { ind = 4; } else { ind = pow_last_digit%4;}
                return digits_3[ind- 1];
             }
        4 => {              
                let digits_4 = [4,6];
                let pow_last_digit = str2.chars().rev().take(2).collect::<String>()
                                     .chars().rev().collect::<String>()
                                     .parse().unwrap_or(0);
                let mut ind: usize = 0;
                if pow_last_digit % 2 == 0 { ind = 2; } else { ind = pow_last_digit%2;}
                return digits_4[ind- 1];
             }
        5 => return 5 as i32,
        6 => return 6 as i32,
        7 => {              
                let digits_7 = [7,9,3,1];
                let pow_last_digit = str2.chars().rev().take(2).collect::<String>()
                                     .chars().rev().collect::<String>()
                                     .parse().unwrap_or(0);
                let mut ind: usize = 0;
                if pow_last_digit % 4 == 0 { ind = 4; } else { ind = pow_last_digit%4;}
                return digits_7[ind- 1];
             }
        8 => {              
                let digits_8 = [8,4,2,6];
                let pow_last_digit = str2.chars().rev().take(2).collect::<String>()
                                     .chars().rev().collect::<String>()
                                     .parse().unwrap_or(0);
                let mut ind: usize = 0;
                if pow_last_digit % 4 == 0 { ind = 4; } else { ind = pow_last_digit%4;}
                return digits_8[ind- 1]; 
             }
        9 => {              
                let digits_9 = [9,1];
                let pow_last_digit = str2.chars().rev().take(2).collect::<String>()
                                     .chars().rev().collect::<String>()
                                     .parse().unwrap_or(0);
                let mut ind: usize = 0;
                if pow_last_digit % 2 == 0 { ind = 2; } else { ind = pow_last_digit%2;}
                return digits_9[ind- 1];
             }
                
        _ => return -1 as i32,
    }
}

fn main ()
{
    println!("{:?}", last_digit("3715290469715693021198967285016729344580685479654510946723", "68819615221552997273737174557165657483427362207517952651"));
}
