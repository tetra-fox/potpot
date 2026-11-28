{
  description = "potpot, lit 3d panels for baseview audio plugins";

  inputs.ci.url = "github:tetra-fox/ci";

  outputs = {ci, ...}: {
    devShells = ci.lib.eachSystem ci.lib.linux (
      pkgs: let
        mingw = ci.lib.mingw pkgs;
      in {
        default = pkgs.mkShell {
          packages =
            [
              (ci.lib.toolchain pkgs ./rust-toolchain.toml)
              pkgs.just
            ]
            # links the x86_64-pc-windows-gnu build that `just check-windows` makes
            ++ mingw.packages;

          env =
            mingw.env
            // {
              LD_LIBRARY_PATH = ci.lib.windowLibs pkgs;
            };
        };
      }
    );

    formatter = ci.formatter;
  };
}
