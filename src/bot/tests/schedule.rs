use crate::bot::schedule::*;

#[test]
fn test_is_weekend() {
  // Thursday January 1st 1970, the Unix epoch
  assert!(!is_weekend(0));
  // Saturday January 1st 2000, 00:00 UTC
  assert!(is_weekend(946_684_800_000));

  // Around the Friday January 5th 2024 -> Saturday January 6th 2024 midnight
  assert!(!is_weekend(1_704_412_800_000)); // Friday 00:00 UTC
  assert!(!is_weekend(1_704_499_140_000)); // Friday 23:59 UTC
  assert!(is_weekend(1_704_499_200_000)); // Saturday 00:00 UTC
  assert!(is_weekend(1_704_502_400_000)); // Saturday 01:00 UTC

  // Around the Sunday January 7th 2024 -> Monday January 8th 2024 midnight
  assert!(is_weekend(1_704_585_600_000)); // Sunday 00:00 UTC
  assert!(is_weekend(1_704_671_999_000)); // Sunday 23:59:59 UTC
  assert!(!is_weekend(1_704_672_000_000)); // Monday 00:00 UTC
}
