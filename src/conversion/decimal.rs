pub fn to_binary(decimal:u32) -> Vec<i32>{

    let mut pow_count:u32 = 0;
    let base:u32 = 2;
    let mut values:Vec<u32> = Vec::new();
   
    let mut binary_vec = Vec::new();
    loop { // 0(n)

        let value = base.pow(pow_count);
        if value > decimal {
            break;
        }
        values.push(value);
        pow_count+=1;
    }

    values.reverse();

    let mut accum:u32 = decimal;

    for val in &values { // 0(n)

        if val <= &accum {

            accum = accum - val;


            binary_vec.push(1);

        } else  {
            binary_vec.push(0);
        }

    }
    binary_vec
    
}