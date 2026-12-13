{
  description = "Thinky native canvas development and testing";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { nixpkgs, ... }:
    let
      system = "aarch64-darwin";
      pkgs = import nixpkgs { inherit system; };
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [ cargo rustc rustfmt pkg-config cmake ];
        LIBCLANG_PATH = "${pkgs.libclang.lib}/lib";
        shellHook = ''
          export CARGO_HOME="$PWD/.cargo-local"
        '';
      };
    };
}
