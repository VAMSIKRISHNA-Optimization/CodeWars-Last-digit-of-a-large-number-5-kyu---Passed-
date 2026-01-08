# CodeWars-Last-digit-of-a-large-number-5-kyu---Passed-
Define a function that takes in two non-negative integers  a a and  b b and returns the last decimal digit of  a to the power of b  . Note that  a a and  b b may be very large!

last_digit("4", "1")            // returns 4
last_digit("4", "2")            // returns 6
last_digit("9", "7")            // returns 9    
last_digit("10","10000000000")  // returns 0


TEST CASES:

#[cfg(test)]
mod tests {
use rand::Rng;

use super::*;

#[test]
fn returns_expected() {
  assert_eq!(last_digit("4", "1"), 4);
  assert_eq!(last_digit("4", "2"), 6);
  assert_eq!(last_digit("9", "7"), 9);
  assert_eq!(last_digit("10","10000000000"), 0);
  assert_eq!(last_digit("1606938044258990275541962092341162602522202993782792835301376","2037035976334486086268445688409378161051468393665936250636140449354381299763336706183397376"), 6);
  assert_eq!(last_digit("3715290469715693021198967285016729344580685479654510946723", "68819615221552997273737174557165657483427362207517952651"), 7);
}

fn random_string() -> String {
    let mut rng = rand::thread_rng();
    let len: usize = rng.gen::<usize>() % 100 + 1;
    let mut result = String::new();
    for _ in 0..len {
        result.push(std::char::from_digit(rng.gen::<u32>() % 10, 10).unwrap());
    }
    return result;
}

#[test]
fn should_work_for_x_pow_0() {
    for i in 0..100 {
        let r = last_digit(&random_string(), "0");
        if i < 1 || r != 1 {
            assert_eq!(r, 1, "x ^ 0 has 1 as last digit");
        }
    }
}

#[test]
fn should_work_for_random_strings() {
    fn solution(str1: &str, str2: &str) -> i32 {
        if str2 == "0" { return 1; }
        let a = str1.chars().last().unwrap().to_string().parse::<i32>().unwrap();
        let b = &str2[std::cmp::max(0, str2.len() as i32 - 2) as usize..].parse::<i32>().unwrap();
        let e = ((b + 3) % 4) + 1;
        let mut p = 1;
        for _ in 0..e { p *= a; }
        p % 10
    }

    for i in 0..100 {
        let a = random_string();
        let b = random_string();
        let r = solution(&a, &b);
        let actual = last_digit(&a, &b);
        if i == 0 {
            // show and test at least one test
            assert_eq!(actual, r, "{}^{} has {} as last digit!", a, b, r);
        }
        if actual != r {
            assert_eq!(actual, r);
        }
    }
}
}
