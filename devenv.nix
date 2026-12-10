# The repository, as devenv evaluates it: https://devenv.sh/
# Nix stays at the boundary: it provides the development shell and declares the hosts.
# Above it, the toolchain of toolchain/ runs every tool itself.
{
  imports = [
    ./nix/development.nix
    ./nix/hosts.nix
  ];

  # The root of the repository, so that no file depends on where it lives:
  # https://nixos.org/manual/nixos/stable/#sec-module-arguments
  _module.args.root = ./.;
}
