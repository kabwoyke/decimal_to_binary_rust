fn main() {
    let mut pow_count:u32 = 0;
    let base:u32 = 2;
    let mut values:Vec<u32> = Vec::new();
    let decimal:u32 = 1100;
    let mut binary_string = String::new();
    let mut binary_vec = Vec::new();
    loop {
        
        let value = base.pow(pow_count);
        if value > decimal {
            break;
        }
        values.push(value);
        // values.reverse();
        pow_count+=1;
    }

    values.reverse();

    let mut accum:u32 = decimal;

    for val in &values {

        if val <= &accum {

            accum = accum - val;

           
            binary_vec.push(1);

        } else  {
            binary_vec.push(0);
        }

        println!("{}" , val)
    }
    println!("{:?}" , binary_vec);
}
