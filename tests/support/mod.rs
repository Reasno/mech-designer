use mech_designer::parts::Design;

pub fn combat_builds() -> [Design; 3] {
    [
        ("轻型配置", [0, 3, 1, 2, 1]),
        ("中型配置", [2, 2, 2, 3, 2]),
        ("重型配置", [5, 4, 3, 5, 4]),
    ]
    .map(|(name, parts)| Design { name: name.into(), parts, livery: 0 })
}
