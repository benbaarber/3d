#version 100

attribute vec3 pos;
attribute vec3 color;
attribute vec3 normal;

uniform mat4 view;
uniform mat4 model;
uniform mat4 proj;
uniform int t;

varying vec3 v_color;
varying vec3 v_normal;
varying vec3 v_world_pos;

void main() {
  vec4 world_pos = model * vec4(pos, 1.0);
  gl_Position = proj * view * world_pos;
  v_color = vec3(1.0, 1.0, 1.0);
  v_normal = mat3(model) * normal;
  v_world_pos = world_pos.xyz;
}
