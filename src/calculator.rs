pub fn calculate_similar_years(
    year_start: u32,
    mut range: i32,
    ) -> () 
{
    println!("Cerco calendari compatibili con il {}", year_start);
    let day: i32 = range % 7;
    let mut actual_year: u32 = year_start;

    while range > 0 
    {
        actual_year -= 1; 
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


pub fn is_leap_year (year: &u32) -> bool
{
    return ((year % 4) == 0 && (year % 100) != 0) || (year % 400) == 0; 
}

