//! The stack frame of one function.

#[cfg(test)]
mod tests {
    use super::super::Reg;
    use super::{Frame, Incoming, LARGEST_FRAME};
    use crate::ir::{SlotId, ValueId};

    // 8 * (slots + values), rounded up to a multiple of 16.
    #[test]
    fn a_frame_holds_every_cell_and_is_a_multiple_of_16() {
        let size = |slots, values| Frame::new(0, slots, values).map(|frame| frame.size());
        assert_eq!(size(0, 0), Some(0));
        assert_eq!(size(0, 1), Some(16));
        assert_eq!(size(1, 1), Some(16));
        assert_eq!(size(1, 2), Some(32));
        assert_eq!(size(2, 2), Some(32));
        assert_eq!(size(2, 3), Some(48));
        assert_eq!(size(7, 0), Some(64));
        for slots in 0..10 {
            for values in 0..10 {
                let cells = i32::try_from(8 * (slots + values)).unwrap();
                let frame = size(slots, values).unwrap();
                assert_eq!(frame % 16, 0, "{slots} slots and {values} values");
                assert!(cells <= frame && frame < cells + 16);
            }
        }
    }

    // The slots are nearest RBP, the parameters first, then the values.
    #[test]
    fn each_cell_has_its_own_offset_below_rbp() {
        let frame = Frame::new(2, 3, 2).unwrap();
        assert_eq!(frame.size(), 48);
        assert_eq!(frame.slot(SlotId(0)), -8);
        assert_eq!(frame.slot(SlotId(1)), -16);
        assert_eq!(frame.slot(SlotId(2)), -24);
        assert_eq!(frame.value(ValueId(0)), -32);
        assert_eq!(frame.value(ValueId(1)), -40);
    }

    // The largest multiple of 16 that a signed 32-bit immediate holds is
    // 0x7fff_fff0 = 2,147,483,632 bytes, which is 268,435,454 cells.
    #[test]
    fn the_largest_frame_is_the_largest_multiple_of_16_in_an_i32() {
        assert_eq!(LARGEST_FRAME, 2_147_483_632);
        let at_limit = Frame::new(0, 268_435_454, 0).unwrap();
        assert_eq!(at_limit.size(), 2_147_483_632);
        assert_eq!(at_limit.slot(SlotId(268_435_453)), -2_147_483_632);
        let below = Frame::new(0, 268_435_000, 453).unwrap();
        assert_eq!(below.size(), 2_147_483_632);
        assert_eq!(below.value(ValueId(452)), -2_147_483_624);
        assert!(Frame::new(0, 268_435_455, 0).is_none());
        assert!(Frame::new(0, 0, 268_435_455).is_none());
        assert!(Frame::new(0, 268_435_454, 1).is_none());
    }

    #[test]
    fn counts_beyond_any_frame_are_refused_without_overflow() {
        assert!(Frame::new(0, usize::MAX, 0).is_none());
        assert!(Frame::new(0, 0, usize::MAX).is_none());
        assert!(Frame::new(0, usize::MAX, usize::MAX).is_none());
        assert!(Frame::new(usize::MAX, usize::MAX, 1).is_none());
        assert!(Frame::new(0, usize::MAX / 8, 1).is_none());
        assert!(Frame::new(0, usize::MAX / 16, usize::MAX / 16).is_none());
    }

    // System V: the first six in RDI, RSI, RDX, RCX, R8, R9; the seventh at
    // RBP + 16, above the saved RBP and the return address; then upwards.
    #[test]
    fn where_each_parameter_arrives() {
        let frame = Frame::new(9, 9, 1).unwrap();
        assert_eq!(frame.incoming(0), Incoming::Register(Reg::Rdi));
        assert_eq!(frame.incoming(1), Incoming::Register(Reg::Rsi));
        assert_eq!(frame.incoming(2), Incoming::Register(Reg::Rdx));
        assert_eq!(frame.incoming(3), Incoming::Register(Reg::Rcx));
        assert_eq!(frame.incoming(4), Incoming::Register(Reg::R8));
        assert_eq!(frame.incoming(5), Incoming::Register(Reg::R9));
        assert_eq!(frame.incoming(6), Incoming::Stack(16));
        assert_eq!(frame.incoming(7), Incoming::Stack(24));
        assert_eq!(frame.incoming(8), Incoming::Stack(32));
    }

    // A caller pushes the arguments beyond six, and 8 bytes of padding
    // first when their number is odd, so that RSP stays a multiple of 16.
    #[test]
    fn the_area_a_caller_pushes_is_a_multiple_of_16() {
        let area = |parameters| {
            let frame = Frame::new(parameters, parameters, 1).unwrap();
            (frame.stack_arguments(), frame.padding(), frame.call_area())
        };
        assert_eq!(area(0), (0, 0, 0));
        assert_eq!(area(6), (0, 0, 0));
        assert_eq!(area(7), (1, 8, 16));
        assert_eq!(area(8), (2, 0, 16));
        assert_eq!(area(9), (3, 8, 32));
        assert_eq!(area(10), (4, 0, 32));
        for parameters in 0..40 {
            let (stack, padding, total) = area(parameters);
            assert_eq!(total % 16, 0, "{parameters} parameters");
            assert_eq!(
                i64::from(total),
                8 * i64::try_from(stack).unwrap() + i64::from(padding)
            );
        }
    }

    // With every parameter in a slot, the farthest incoming argument and
    // the area a caller pushes are both inside a frame that fits.
    #[test]
    fn the_largest_parameter_list_fits_with_its_frame() {
        let frame = Frame::new(268_435_454, 268_435_454, 0).unwrap();
        assert_eq!(frame.stack_arguments(), 268_435_448);
        assert_eq!(frame.padding(), 0);
        assert_eq!(frame.call_area(), 2_147_483_584);
        assert_eq!(frame.incoming(268_435_453), Incoming::Stack(2_147_483_592));
    }

    #[test]
    #[should_panic(expected = "verified IR names only the values the function defines")]
    fn a_value_beyond_the_count_is_a_broken_promise() {
        let _ = Frame::new(0, 1, 2).unwrap().value(ValueId(2));
    }

    #[test]
    #[should_panic(expected = "verified IR names only the slots the function has")]
    fn a_slot_beyond_the_count_is_a_broken_promise() {
        let _ = Frame::new(0, 1, 2).unwrap().slot(SlotId(1));
    }

    #[test]
    #[should_panic(expected = "verified IR gives every parameter a slot")]
    fn more_parameters_than_slots_is_a_broken_promise() {
        let _ = Frame::new(3, 2, 1);
    }
}
