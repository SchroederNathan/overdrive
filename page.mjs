export default {
  name: 'rogue-shooter-exact',
  package: 'rogue-shooter-exact',
  title: 'OVERSLOP — Endless Arena',
  tier: 'whole',
  devices: true,
  frameRate: true,
  html: 'web/index.html',
  files: ['favicon.ico', 'web/icon.svg', 'web/apple-touch-icon.png', 'web/overslop.jpg', 'web/quality.mjs', 'web/party.mjs', 'web/couriers.webp'],
  seed: 1,
  shaders: 'Ink contours, cel-shaded terrain, animated combatants and first-person effects',
  // Exact checks the precise list of sidecar names still held by each compiler.
  namesHeld: {
    nightly: ['Args', 'Down', 'Entity', 'Motion', 'Move', 'Pointer', 'Pose', 'Quat', 'Vec2', 'Vec3'],
    stable: ['Args', 'Axis', 'Down', 'Entity', 'Motion', 'Move', 'Picture', 'Pointer', 'Pose', 'Quat', 'State', 'Vec2', 'Vec3', 'WorldPose'],
  },
  start: options => ({ paused: !!options.paused, entry: options.entry ?? 0 }),
};
