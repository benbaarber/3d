#version 100
precision mediump float;

varying vec3 v_color;
varying vec3 v_normal;
varying vec3 v_world_pos;

uniform vec3 light_pos;

void main() {
  vec3 norm = normalize(v_normal);
  vec3 light_dir = normalize(light_pos - v_world_pos);

  float diff = max(dot(norm, light_dir), 0.0);
  vec3 ambient = v_color * 0.2;
  vec3 diffuse = v_color * diff * 0.8;
  gl_FragColor = vec4(ambient + diffuse, 1.0);
}
