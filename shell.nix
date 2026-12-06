# Dev shell for NixOS. Macroquad dlopens stuff at runtime and searches via LD_LIBRARY_PATH
{
  pkgs ? import <nixpkgs> { },
}:

pkgs.mkShell {
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (
    with pkgs;
    [
      # Wayland
      wayland
      libxkbcommon
      libdecor
      # X11 fallback
      pkgs.libx11
      pkgs.libxi
      pkgs.libxcursor
      # OpenGL / EGL (libglvnd)
      libGL
      # Audio
      alsa-lib
    ]
  ) + ":/run/opengl-driver/lib";
}
