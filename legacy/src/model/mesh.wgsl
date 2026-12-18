struct Camera {
    view: mat4x4f,
    projection: mat4x4f,
    display: vec4f, // wireframe, edge width, clear value, center value
}
struct Vertex {
    position: array<f32,3>,
    normal: array<f32,3>,
    uv: vec2f,
    color: vec4f,
}
struct Varying {
    @builtin(position) clip: vec4f,
    @location(0) pos: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) color: vec4f,
    @location(4) edge: vec3f,
    @location(5) @interpolate(flat) backdrop: u32,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var<storage,read> vertices: array<Vertex>;
@group(1) @binding(1) var<storage,read> indices: array<u32>;
@group(1) @binding(2) var albedo: texture_2d<f32>;
@group(1) @binding(3) var colors: sampler;
@group(1) @binding(4) var<uniform> surface: vec4f;

@vertex fn vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) instance: u32) -> Varying {
    var out: Varying;
    if instance == 0u {
        let corner = array(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3))[i];
        out.clip = vec4f(corner,1,1);
        out.uv = corner;
        out.backdrop = 1u;
        return out;
    }
    let v = vertices[indices[i]];
    let p = camera.view * vec4f(v.position[0],v.position[1],v.position[2],1);
    out.clip = camera.projection * p;
    out.pos = p.xyz;
    out.normal = (camera.view * vec4f(v.normal[0],v.normal[1],v.normal[2],0)).xyz;
    out.uv = v.uv;
    out.color = v.color;
    out.edge[i%3u] = 1.;
    return out;
}

fn studio_light(n: vec3f, v: vec3f, l: vec3f, base: vec3f, rough: f32, metal: f32) -> vec3f {
    let diffuse = max(0.,dot(n,l));
    let half_vec = normalize(l+v);
    let shine = pow(max(0.,dot(n,half_vec)), mix(180.,6.,rough));
    let reflectance = mix(vec3f(0.075),base,metal);
    return (base * (1.-metal)*0.8 + reflectance * shine * (2.6-rough*2.)) * diffuse;
}

@fragment fn fragment(in: Varying) -> @location(0) vec4f {
    let albedo_color = textureSample(albedo,colors,in.uv) * in.color;
    let face = cross(dpdy(in.pos),dpdx(in.pos));
    let distance = in.edge / max(fwidth(in.edge),vec3f(0.00001));
    if in.backdrop > 0u {
        let bg = mix(camera.display.w,camera.display.z,smoothstep(0.,1.3,length(in.uv)));
        return vec4f(vec3f(bg),1);
    }
    if albedo_color.a < 0.5 { discard; }
    let view = normalize(-in.pos);
    var normal = normalize(select(face,in.normal,length(in.normal)>0.001));
    if dot(normal,view) < 0. { normal = -normal; }
    let rough = clamp(surface.x,0.,1.);
    let metal = clamp(surface.y,0.,1.);
    let base = albedo_color.rgb;
    let sky = mix(vec3f(0.13,0.14,0.18),vec3f(0.54),0.5*normal.y+0.5);
    let key = normalize((camera.view * vec4f(3,4,5,0)).xyz);
    let rim = normalize((camera.view * vec4f(-3,2,-2,0)).xyz);
    var light = sky * base * (1.0-metal*0.48);
    light += studio_light(normal,view,key,base,rough,metal);
    light += vec3f(0.40,0.53,0.72)*studio_light(normal,view,rim,base,rough,metal);
    light += pow(1.-max(0.,dot(view,normal)),3.) * (0.1+metal*0.3);
    var result = pow(max(light,vec3f(0)),vec3f(1./2.2));
    if camera.display.x > 0. {
        let nearest = min(distance.x,min(distance.y,distance.z));
        let line = 1.-smoothstep(0.,camera.display.y,nearest);
        result = mix(vec3f(0.10) + result*0.13,vec3f(0.83,0.88,0.94),line);
    }
    return vec4f(result,1);
}
