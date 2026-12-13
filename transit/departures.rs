// Times are minutes after midnight on a single local service day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Run {
    trip: &'static str,
    day: u32,
    start: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Departure {
    run: Run,
    arrival: u16,
    canceled: bool,
}

fn cancel(board: &mut [Departure], key: Run) -> Result<(), &'static str> {
    let mut hits = board.iter_mut().filter(|row| row.run == key);
    let row = hits.next().ok_or("unknown departure")?;
    if hits.next().is_some() {
        return Err("ambiguous departure");
    }
    row.canceled = true;
    Ok(())
}

// Single direct ride. Arrival time wins, then the earlier departure.
fn best(board: &[Departure], day: u32, after: u16) -> Option<Departure> {
    board
        .iter()
        .filter(|row| !row.canceled && row.run.day == day && row.run.start >= after)
        .min_by_key(|row| (row.arrival, row.run.start))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    const DAY: u32 = 20261210;
    fn bus(minute: u16, end: u16) -> Departure {
        Departure {
            run: Run {
                trip: "A",
                day: DAY,
                start: 480 + minute,
            },
            arrival: 480 + end,
            canceled: false,
        }
    }
    #[test]
    fn only_the_selected_run_is_canceled() {
        let mut tomorrow = bus(10, 30);
        tomorrow.run.day += 1;
        let mut board = [bus(0, 45), bus(10, 30), bus(16, 36), tomorrow];
        let key = board[1].run;
        cancel(&mut board, key).unwrap();
        assert_eq!(board.map(|r| r.canceled), [false, true, false, false]);
    }
    #[test]
    fn later_departure_can_arrive_first() {
        let board = [bus(0, 45), bus(16, 36)];
        assert_eq!(best(&board, DAY, 479), Some(bus(16, 36)));
        assert_eq!(best(&board, DAY, 497), None);
    }
    #[test]
    fn invalid_updates_leave_board_unchanged() {
        let original = [bus(10, 30); 2];
        let mut board = original;
        assert_eq!(
            cancel(&mut board, bus(10, 30).run),
            Err("ambiguous departure")
        );
        assert_eq!(
            cancel(&mut board, bus(20, 40).run),
            Err("unknown departure")
        );
        assert_eq!(board, original);
    }
}
