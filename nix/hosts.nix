# The hosts that this repository declares: one machine of devenv each,
# with its NixOS configuration in hosts/<name>/configuration.nix: https://devenv.sh/machines/
# `build hosts`, `check tests.hosts` and `switch` build the system of a host with
# `devenv build outputs.hosts.<name>`.
{
  lib,
  config,
  root,
  ...
}:
let
  # The commit that a host reports as the revision of its configuration, dirty or not.
  # On a dirty tree, fetchGit sets rev to zeros and the commit in dirtyRev, with the suffix -dirty.
  repository = builtins.fetchGit root;
  configurationRevision = repository.dirtyRev or repository.rev;
in
{
  machines.workstation = {
    system = "x86_64-linux";
    # NixOS in WSL has no hardware for nixos-facter to detect.
    hardware.facter = null;
    nixos = {
      imports = [ ../hosts/workstation/configuration.nix ];
      system = { inherit configurationRevision; };
    };
  };

  # The system of each host. `devenv build` alone also builds the disko scripts of
  # `devenv machines install`, which fail without disks, as in WSL.
  outputs.hosts = lib.mapAttrs (_: machine: machine.build.nixos) config.machines;
}
