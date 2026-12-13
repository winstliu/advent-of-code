use z3::{Solver, ast::Char};

pub fn part_1(contents: &str) -> Result<u64, String> {
    contents
        .lines()
        .try_fold(0, |acc, barcode| Ok(acc + instruction_length(barcode)?))
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let barcode = contents.replace(['\r', '\n'], "");
    instruction_length(&barcode)
}

fn instruction_length(barcode: &str) -> Result<u64, String> {
    let chars = barcode.chars().collect::<Vec<_>>();

    let solver = Solver::new();
    let consts = chars
        .iter()
        .enumerate()
        .map(|(index, color)| {
            let c = Char::fresh_const(&index.to_string());
            if *color != '?' {
                solver.assert(c.eq(Char::from_char(*color))); // Unsure why this can't just be c.eq(*color)
            }
            c
        })
        .collect::<Vec<_>>();

    for instruction_length in 1..=chars.len() {
        solver.push();
        let solution_consts = (0..instruction_length)
            .map(|index| Char::fresh_const(&format!("solution_{index}")))
            .collect::<Vec<_>>();

        for chunk in consts.chunks(instruction_length) {
            for (index, c) in chunk.iter().enumerate() {
                solver.assert(solution_consts[index].eq(c));
            }
        }

        match solver.check() {
            z3::SatResult::Sat => {
                return Ok(instruction_length as u64);
            }
            z3::SatResult::Unknown => {
                return Err("z3 returned unknown".to_string());
            }
            z3::SatResult::Unsat => {
                solver.pop(1).expect("Mismatched push/pops");
            }
        }
    }

    Err(format!("Could not find a solution for '{barcode}'"))
}
