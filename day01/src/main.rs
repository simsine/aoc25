fn main() {
    let mut password = 0;
    let mut position = 50;

    let mut line_number = 0;

    for line in include_str!("input.txt").lines() {

        line_number = line_number + 1;

        let split = line.split_at(1);
        let direction = split.0.as_bytes();
        let rotation = split.1.parse::<i32>().expect(format!("Unexpected number value in input on line: {line_number}").as_str());

        match direction {
            b"L" => {
                position -= rotation;

                // We do full rotations while we are outside of bounds
                // because input rotation can be an arbitrary number of rotations
                while position < 0 {
                    position += 100;
                }

                if position == 0 {
                    password += 1;
                }
            },
            b"R" => {
                position += rotation;

                while position > 99 {
                    position -= 100;
                }

                if position == 0 {
                    password += 1;
                }
            },
            _ => panic!("Unexpected direction value on line: {line_number}")
        }
    }
    println!("The password is: {password}");
}
