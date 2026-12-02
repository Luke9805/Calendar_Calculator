pub fn calculate_similar_years(
    year_start: i32,
    mut range: i32,
    ff: bool) -> () 
{   
    println!("Cerco calendari compatibili con il {}", year_start);
    let day: i32 = range % 7;
    let mut actual_year: i32 = year_start;

    let change: i32 = match ff {
            true => 1,
            false => -1,
        };

    while range > 0 
    {
        actual_year = actual_year + change * 1; 
        if is_leap_year(&actual_year) {
            range -= 2;
        }
        else {
            range -= 1;
        }

        if range < 0 {
            break;
        }

        if range % 7 == day && is_leap_year(&actual_year) == is_leap_year(&year_start){
            println!("L'anno {} è compatibile", actual_year)
        }

    }
}


pub fn is_leap_year (year: &i32) -> bool
{
    return ((year % 4) == 0 && (year % 100) != 0) || (year % 400) == 0; 
}

