{
  description = "Fetch dependency sources with their git history, for agents to read";

  inputs.nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.xz";

  outputs =
    { self, nixpkgs }:
    let
      forAllSystems = nixpkgs.lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          # git and tar are run as commands, tar runs gzip for `-z`.
          runtime = [
            pkgs.gitMinimal
            pkgs.gnutar
            pkgs.gzip
          ];
        in
        {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "depsrc";
            version = (pkgs.lib.importTOML ./Cargo.toml).package.version;
            src = self;
            cargoHash = "sha256-BTOf+0CcqXc75q1gSw6eysAiRjt5wjblcBVn29h0VW0=";

            nativeBuildInputs = [
              pkgs.makeWrapper
              pkgs.installShellFiles
              pkgs.pkg-config
            ];
            # nixpkgs makes aws-lc-sys link the system library.
            buildInputs = [ pkgs.aws-lc ];
            nativeCheckInputs = runtime;

            # The user's PATH comes after, for ssh and git helpers.
            postInstall = ''
              wrapProgram $out/bin/depsrc --prefix PATH : ${pkgs.lib.makeBinPath runtime}
            ''
            # Completions call back the installed binary.
            + pkgs.lib.optionalString (pkgs.stdenv.buildPlatform.canExecute pkgs.stdenv.hostPlatform) ''
              installShellCompletion --cmd depsrc \
                --bash <(COMPLETE=bash $out/bin/depsrc) \
                --zsh <(COMPLETE=zsh $out/bin/depsrc) \
                --fish <(COMPLETE=fish $out/bin/depsrc)
            '';

            meta.mainProgram = "depsrc";
          };
        }
      );
    };
}
