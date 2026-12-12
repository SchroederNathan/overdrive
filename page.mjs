export default {
  name: 'rogue-shooter-exact',
  package: 'rogue-shooter-exact',
  title: 'Overdrive — Break the Cycle',
  tier: 'whole',
  devices: true,
  html: 'web/index.html',
  seed: 1,
  shaders: 'Ink contours, cel-shaded terrain, animated combatants and first-person effects',
  start: options => ({ paused: !!options.paused }),
};
