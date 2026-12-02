//! The file's length unit, from its `LENGTH_UNIT` declarations (R6).

/// Metres per file unit. Millimetres when the file names no length unit.
pub fn unit_meters(step: &str) -> f32 {
    // Only declarations that are a LENGTH_UNIT count, so plane-angle and solid-angle units are skipped.
    let decls = step.split(';').filter(|d| d.contains("LENGTH_UNIT"));
    let mut si = None;
    for d in decls {
        let d: String = d
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_ascii_uppercase();
        if let Some(conv) = d.find("CONVERSION_BASED_UNIT('") {
            let name = &d[conv + 23..];
            let name = &name[..name.find('\'').unwrap_or(0)];
            match name {
                "INCH" | "IN" => return 0.0254,
                "FOOT" | "FT" => return 0.3048,
                _ => {}
            }
        } else if d.contains("SI_UNIT(.MILLI.,.METRE.)") {
            si.get_or_insert(0.001);
        } else if d.contains("SI_UNIT(.CENTI.,.METRE.)") {
            si.get_or_insert(0.01);
        } else if d.contains("SI_UNIT($,.METRE.)") {
            si.get_or_insert(1.0);
        }
    }
    si.unwrap_or(0.001)
}

#[cfg(test)]
mod tests {
    use super::unit_meters;

    #[test]
    fn units() {
        assert_eq!(
            unit_meters("#5=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));"),
            0.001
        );
        assert_eq!(
            unit_meters("#5=( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.) );"),
            0.01
        );
        assert_eq!(
            unit_meters("#5=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.));"),
            1.0
        );
        // An inch unit is defined via a millimetre one; the inch wins.
        let inch = "#5=(CONVERSION_BASED_UNIT('INCH',#9)LENGTH_UNIT()NAMED_UNIT(#8));\n\
                    #7=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));";
        assert_eq!(unit_meters(inch), 0.0254);
        assert_eq!(
            unit_meters("#5=(CONVERSION_BASED_UNIT('FOOT',#9)LENGTH_UNIT()NAMED_UNIT(#8));"),
            0.3048
        );
        assert_eq!(
            unit_meters("#6=(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.));"),
            0.001
        );
    }
}
