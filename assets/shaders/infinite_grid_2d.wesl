import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct GridUniforms {
    grid_scale: f32,
    line_thickness: f32,
    grid_color: vec4<f32>,
}

// Bevy 0.20 relies on constants::MATERIAL_BIND_GROUP for custom materials
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> config: GridUniforms;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let coord = mesh.world_position.xy / config.grid_scale;
    
    // 1. Calculate distance from the grid line center (using whole number alignment)
    let grid_dist = abs(fract(coord) - 0.5);
    
    // 2. Convert that distance to screen pixels using fwidth
    let screen_dist = grid_dist / fwidth(coord);
    
    // 3. Find the closest line axis (X or Y)
    let line_dist = min(screen_dist.x, screen_dist.y);
    
    // 4. Smooth out the edge, ensuring it stays at least 1-1.5 pixels wide on screen
    let target_thickness = max(config.line_thickness, 1.0);
    let c = 1.0 - smoothstep(0.0, target_thickness, line_dist);
    
    if (c <= 0.0) {
        discard;
    }
    
    return vec4<f32>(config.grid_color.rgb, config.grid_color.a * c);
}