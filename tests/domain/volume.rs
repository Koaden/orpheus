use orpheus_domain::Volume;

#[test]
fn is_at_its_loudest_by_default() {
    assert_eq!(100, Volume::default().percent());
}

#[test]
fn cannot_be_louder_than_the_maximum() {
    assert_eq!(Volume::MAX, Volume::new(150));
}
