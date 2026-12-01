#[cfg(test)]
mod tests {
    fn validate_wgsl(label: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|error| panic!("{label} WGSL parse failed: {error}"));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator.validate(&module)
            .unwrap_or_else(|error| panic!("{label} WGSL validation failed: {error}"));
    }

    #[test]
    fn atlas_sampling_shader_parses_and_validates() {
        validate_wgsl("atlas", include_str!("../shaders/atlas_sampling.wgsl"));
    }

    #[test]
    fn texture_array_sampling_shader_parses_and_validates() {
        validate_wgsl("texture array", include_str!("../shaders/texture_array_sampling.wgsl"));
    }
}
