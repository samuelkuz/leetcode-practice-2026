mod anduril_prep;
mod problems;
use problems::*;

fn main() {
    // let test = Q1Concatenation::get_concatenation(vec![1,2,1]);
    // println!("{:?}", test);

    // let test2 = Q2Shuffle::shuffle(vec![2,5,1,3,4,7], 3);
    // println!("{:?}", test2);

    // let test3 = ArrayQ3MaxConsecutiveOnes::find_max_consecutive_ones(vec![1,1,0,1,1,1]);
    // println!("{:?}", test3);

    // let test4 = ArrayQ4SetMismatch::find_error_nums(vec![1, 2, 2, 4]);
    // println!("{:?}", test4);

    // let test5 = Q5SmallerNumbersThanCurrent::smaller_numbers_than_current(vec![8,1,2,2,3]);
    // println!("{:?}", test5);

    // let test6 = Q6FindDisappearedNumbers::find_disappeared_numbers(vec![4,3,2,7,8,2,3,1]);
    // println!("{:?}", test6);

    // let test7 = StackQ1BuildArrayWithStack::build_array(vec![1,3], 3);
    // println!("{:?}", test7);

    // let test8 = StackQ2EvalRPN::eval_rpn(vec!["10".to_string(),"6".to_string(),"9".to_string(),"3".to_string(),"+".to_string(),"-11".to_string(),"*".to_string(),"/".to_string(),"*".to_string(),"17".to_string(), "9".to_string(),"3".to_string(),"+".to_string(),"-11".to_string(),"*".to_string(),"/".to_string(),"*".to_string(),"17".to_string(),"+".to_string(),"5".to_string(),"+".to_string(),"5".to_string(),"+".to_string()]);
    // println!("{:?}", test8);

    // let test9 = StackQ3ExclusiveTime::exclusive_time(2, vec!["0:start:0".to_string(),"1:start:2".to_string(),"1:end:5".to_string(),"0:end:6".to_string()]);
    // println!("{:?}", test9); // Should output [3, 4]

    // let test10 = StackQ4DiscountedPrices::final_prices(vec![8,4,6,2,3]);
    // println!("{:?}", test10);

    // let test11 = StackQ5DailyTemperatures::daily_temperatures(vec![73, 74, 75, 71, 69, 72, 76, 73]);
    // println!("{:?}", test11);

    // let test12 = StackQ6LargestRectangle::largest_rectangle_area(vec![2,1,5,6,2,3]);
    // println!("{:?}", test12);

    let test13 = StackQ7ValidSubarrays::valid_subarrays(vec![1,4,2,5,3]);
    println!("{:?}", test13);
}
