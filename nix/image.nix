# The container image: the static binary, a non-root user and one volume each for the database and
# the master key, so they are backed up apart (docs/self-hosting.md).
{ dockerTools, muninn }:
let
  user = "65532";
  state = "/var/lib/muninn";
in
dockerTools.buildLayeredImage {
  name = "muninn";
  tag = "latest";
  # New named volumes take the ownership and mode of these directories. SQLite needs /tmp.
  fakeRootCommands = ''
    mkdir -p .${state}/data .${state}/key tmp
    chmod 0700 .${state}/data .${state}/key
    chown -R ${user}:${user} .${state}
    chmod 1777 tmp
  '';
  enableFakechroot = false;
  config = {
    Entrypoint = [ "${muninn}/bin/muninn" ];
    User = "${user}:${user}";
    WorkingDir = state;
    Env = [
      "PATH=${muninn}/bin"
      "MUNINN_LISTEN_ADDR=0.0.0.0:8080"
      "MUNINN_DATABASE_PATH=${state}/data/muninn.db"
      "MUNINN_MASTER_KEY_FILE=${state}/key/master.key"
    ];
    ExposedPorts."8080/tcp" = { };
    Volumes = {
      "${state}/data" = { };
      "${state}/key" = { };
    };
    Labels = {
      "org.opencontainers.image.source" = "https://github.com/jaoppb/muninn";
      "org.opencontainers.image.licenses" = "AGPL-3.0-only";
    };
  };
}
