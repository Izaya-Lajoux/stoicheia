# The workstation: NixOS in WSL, with what a clone of this repository needs before its
# development shell loads: Nix, Git, direnv and devenv.
# nix/hosts.nix declares it as a machine of devenv, which sets its platform.
{ inputs, pkgs, ... }:
{
  imports = [ inputs.nixos-wsl.nixosModules.default ];

  wsl.enable = true;
  wsl.defaultUser = "nixos";

  # `nix shell nixpkgs#devenv` needs both, to bring devenv to a host that lacks it.
  nix.settings.experimental-features = [
    "nix-command"
    "flakes"
  ];

  # devenv.lock alone chooses the Nixpkgs revision of this host.
  nix.channel.enable = false;

  programs = {
    git.enable = true;

    # Also enables the hook of each shell. The .envrc of the repository loads devenv.
    direnv.enable = true;
    # The shell of devenv exports dozens of variables: no list of them on each load.
    # https://direnv.net/man/direnv.toml.1.html
    direnv.settings.global.hide_env_diff = true;
  };

  # From the Nixpkgs revision of devenv.lock: its version must match the devenv input of devenv.yaml.
  environment.systemPackages = [ pkgs.devenv ];

  # Release of the first installation of this host.
  # Read the documentation of this option before changing it.
  system.stateVersion = "26.05";
}
