use core::num;

const MAX_POINTS: u32 = 100_000;
fn main(){
 //#region variables
    let mut x = 5;
    println!("The value of x is: {x}");
    if x == 10{
        println!("x is ten!");
    } else {
        println!("x is not ten!");
    }
    x = 15;
    let y:i32 = 90;
    println!("The new value of y is: {}",y);

    let number = "T-H-R-E-E";
    println!("The number is: {number}");
    let number = 6;
    println!("The number + 2 is: {}", number + 2);
    println!("The maximum points are: {MAX_POINTS}");
    //#endregion
    //call_me();
    call_me(3);
    let original_price = 51;
    println!("The sales price is: {}", sales_price(original_price));
    print!("square of 6 is: {}", square(6));
}
fn call_me(number: i32){
    for i in 0..number{
        println!("Ring! calling number: {}",i+1);
    }
    for i in 1..=number{
        println!("Ring! calling number: {}",i);
    }
}
fn sales_price(price: i32) -> i32{
    if is_even(price){
        price - 10
    }
    else{
        price -3
    }
}
fn is_even(number: i32) -> bool {
    number % 2 == 0
}
fn square(number: i32) -> i32 {
    number * number
}