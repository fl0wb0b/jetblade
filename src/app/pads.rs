//! Im Duell darf das verbliebene Pad bei einem Verbindungsabbruch nicht
//! auf das andere Fahrzeug wechseln. Geräte-IDs gelten für dieses Rennen.
pub(super) fn assign<T: Copy + Eq>(
    slots: &mut [Option<T>; 2],
    connected: impl Iterator<Item = T> + Clone,
) {
    if *slots == [None, None] {
        let mut ids = connected;
        let (a, b) = (ids.next(), ids.next());
        *slots = if b.is_some() { [a, b] } else { [None, a] };
        return;
    }
    for id in connected.clone() {
        if slots.contains(&Some(id)) {
            continue;
        }
        if let Some(slot) = slots
            .iter_mut()
            .find(|slot| slot.is_none_or(|old| !connected.clone().any(|other| other == old)))
        {
            *slot = Some(id);
        }
    }
}

#[test]
fn disconnect_and_reconnect_never_transfer_the_remaining_pad() {
    for kept in [11, 22] {
        let mut slots = [None; 2];
        for ids in [&[11, 22][..], &[kept], &[], &[kept], &[22, 11]] {
            assign(&mut slots, ids.iter().copied());
            assert_eq!(slots, [Some(11), Some(22)]);
        }
        assign(&mut slots, [kept, 33].into_iter());
        assert_eq!(slots[if kept == 11 { 0 } else { 1 }], Some(kept));
        assert!(slots.contains(&Some(33)));
    }
    let mut slots = [None; 2];
    assign(&mut slots, [41].into_iter());
    assert_eq!(slots, [None, Some(41)]);
    assign(&mut slots, [41, 42].into_iter());
    assert_eq!(slots, [Some(42), Some(41)]);
}
