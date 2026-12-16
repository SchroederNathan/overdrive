export default {
  name: 'rogue-shooter-exact',
  package: 'rogue-shooter-exact',
  title: 'OVERSLOP — Endless Arena',
  tier: 'whole',
  devices: true,
  frameRate: true,
  html: 'web/index.html',
  files: ['favicon.ico', 'web/icon.svg', 'web/apple-touch-icon.png', 'web/overslop.jpg', 'web/quality.mjs', 'web/party.mjs', 'web/directory.mjs', 'web/couriers.webp', 'web/racers.webp', 'web/crosswind.webp', 'web/routes.webp'],
  seed: 1,
  shaders: 'Ink contours, cel-shaded terrain, animated combatants and first-person effects',
  // Exact checks the precise list of sidecar names still held by each compiler.
  // Sample occurs in WGSL textureSampleLevel. The stable compiler also
  // retains the Online resource name alongside Picture and State.
  namesHeld: {
    nightly: ['Args', 'Down', 'Entity', 'Motion', 'Move', 'Pointer', 'Pose', 'Quat', 'Sample', 'Vec2', 'Vec3'],
    stable: ['Args', 'Axis', 'Down', 'Entity', 'Motion', 'Move', 'Online', 'Picture', 'Pointer', 'Pose', 'Quat', 'Sample', 'State', 'Vec2', 'Vec3', 'WorldPose'],
  },
  start: options => ({ paused: !!options.paused, entry: options.entry ?? 0 }),
};
