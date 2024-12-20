use utils::read_file_lines;

fn main() {
    println!("Part A result is {} and Part B result is {}", part_a(), part_b())
}


fn part_a() -> i32 
{
    let mut result : i32 = 0;
    if let Ok(lines) = read_file_lines("./src/input.txt") {
        for line in lines.flatten() {
            let levels = line.split_whitespace().collect::<Vec<_>>();
            let mut count : usize = 2;

            while count < levels.len() {
                let second_previous_level = levels[count - 2].parse::<i32>().unwrap();
                let previous_level = levels[count - 1].parse::<i32>().unwrap();
                let current_level = levels[count].parse::<i32>().unwrap();


                if second_previous_level < previous_level && previous_level < current_level && (current_level - previous_level).abs() <= 3 &&  (second_previous_level - previous_level).abs() <= 3
                {
                    count +=1;
                }
                else if second_previous_level > previous_level && previous_level > current_level && (current_level - previous_level).abs() <= 3 &&  (second_previous_level - previous_level).abs() <= 3
                {
                    count +=1;
                }
                else
                {
                    break;
                }
            }

            if count >= levels.len()
            {
                result += 1;
            }
        }
    }

    return result;
}

fn part_b() -> i32
{
    let mut result : i32 = 0;
    if let Ok(lines) = read_file_lines("./src/input.txt") {
        for line in lines.flatten() {
            let levels = line.split_whitespace().collect::<Vec<_>>();
            let mut x_pointer : usize = 0;
            let mut y_pointer : usize = 1;
            let mut z_pointer : usize = 2;
            let mut unsafe_count: i32 = 0;

            while z_pointer < levels.len() {
                let current_level  = levels[z_pointer].parse::<i32>().unwrap();
                let previous_level  = levels[y_pointer].parse::<i32>().unwrap();
                let second_previous_level  = levels[x_pointer].parse::<i32>().unwrap();

                println!("Currently evaluating {} {} {} with unsafe_counter {}", second_previous_level, previous_level, current_level, unsafe_count );

                if second_previous_level > previous_level && previous_level < current_level
                {
                    println!("Skipping x: {} as adjacent levels not moving in same direction", second_previous_level);

                    if x_pointer > 0
                    {
                        let third_previous_level = levels[x_pointer-1].parse::<i32>().unwrap();
                        println!("Test! x-1 : {} , x : {}, y :{}, z: {}", third_previous_level, second_previous_level, previous_level, current_level);

                        if third_previous_level < second_previous_level && second_previous_level > previous_level && previous_level > current_level ||
                        third_previous_level > second_previous_level && second_previous_level > previous_level && previous_level < current_level
                        {
                            println!("There is a direction change in values, increasing unsafe_count");
                            unsafe_count+=1;
                        }
                    }
                    
                    x_pointer = y_pointer + 1;
                    y_pointer = x_pointer + 1;
                    z_pointer = y_pointer + 1;
                    unsafe_count+=1;
                    continue;
                } 

                if second_previous_level < previous_level && previous_level > current_level
                {
                    println!("Skipping z: {} as adjacent levels not moving in same direction", current_level);

                    if second_previous_level < previous_level && previous_level > current_level || 
                    second_previous_level > previous_level && previous_level < current_level
                    {
                        println!("There is a direction change in values, increasing unsafe_count");
                        unsafe_count+=1;
                    }

                    z_pointer += 1;
                    unsafe_count+=1;
                    continue;
                } 


                if (current_level - previous_level).abs() > 3 || (current_level - previous_level).abs() == 0
                {
                    println!("Skipping y : {} first as adjacent levels 0 > diff < 3", previous_level);

                    y_pointer += 1;
                    z_pointer = y_pointer + 1;
                    unsafe_count+=1;
                    continue;
                } 

                if (second_previous_level - previous_level).abs() > 3 || (second_previous_level - previous_level).abs() == 0
                {
                    println!("Skipping x as adjacent levels 0 > diff < 3");
                    x_pointer = y_pointer;
                    y_pointer += 1;
                    z_pointer = y_pointer + 1;
                    unsafe_count+=1;
                    continue;
                } 

                x_pointer += 1;
                y_pointer += 1;
                z_pointer += 1;
            }

            if unsafe_count < 2
            {
                println!("{:?} is safe, safe count {}", levels, unsafe_count);
                result += 1;
            }
        }
    }

    return result;
}

// Test Cases
// Part a 
// 7 6 4 2 1
// 1 2 7 8 9

// Part b 
// 70 73 74 71 69 68
// 71 69 68 70 73 74
// 70 73 76 71 69 72
// 80 78 75 77 74 71
// 80 78 75 77 74 68
// 1 3 2 4 5
// 1 2 2 3 4