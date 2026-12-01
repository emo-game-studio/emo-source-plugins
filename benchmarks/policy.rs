#[no_mangle]
pub extern "C" fn primary(team: u32, preference: u32) -> u32 {
    if (2..=7).contains(&preference) { preference } else { team }
}

#[no_mangle]
pub extern "C" fn countdown(remaining_ms: u32, previous: u32) -> u32 {
    let next = remaining_ms.div_ceil(1000);
    if next == previous { 0 } else { next }
}

/// The benchmark host owns a valid buffer of count entries for this call.
#[no_mangle]
pub unsafe extern "C" fn vote(roster: *const u8, count: u32) -> u32 {
    let entries = unsafe { std::slice::from_raw_parts(roster, count as usize) };
    let mut eligible = 0;
    let mut votes = 0;
    for &entry in entries {
        eligible += u32::from(entry != 0);
        votes += u32::from(entry == 2);
    }
    u32::from(eligible != 0 && 5 * votes >= 3 * eligible)
}
