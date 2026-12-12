export default {
  name: 'rogue-shooter-exact',
  package: 'rogue-shooter-exact',
  title: 'Range 07',
  tier: 'whole',
  devices: true,
  html: 'web/index.html',
  seed: 1,
  shaders: 'Ink outlines and cel shading with a first-person rig and range targets',
  start: options => ({ paused: !!options.paused }),
};
