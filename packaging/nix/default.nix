{ lib, stdenv, src, autoPatchelfHook, wrapGAppsHook3, dpkg, makeWrapper,
  gtk3, webkitgtk_4_1, libsoup_3, openssl, glib, librsvg, gdk-pixbuf,
  glib-networking, gsettings-desktop-schemas, libayatana-appindicator,
  libglvnd, libx11, libxcursor, libxrandr, libxinerama, libxi, libxxf86vm,
  libxext, libxrender, libxtst, alsa-lib, libpulseaudio, udev, xdg-utils, desktop-file-utils }:
let
  runtimeLibraries = [ libglvnd libx11 libxcursor libxrandr libxinerama libxi
    libxxf86vm libxext libxrender libxtst alsa-lib libpulseaudio udev ];
in stdenv.mkDerivation {
  pname = "urod-launcher";
  version = "2.0.0";
  inherit src;
  nativeBuildInputs = [ autoPatchelfHook wrapGAppsHook3 dpkg makeWrapper ];
  buildInputs = [ gtk3 webkitgtk_4_1 libsoup_3 openssl glib librsvg gdk-pixbuf
    glib-networking gsettings-desktop-schemas libayatana-appindicator
    stdenv.cc.cc.lib ] ++ runtimeLibraries;
  unpackPhase = ''
    runHook preUnpack
    dpkg-deb -x "$src" unpacked
    runHook postUnpack
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p "$out"
    cp -a unpacked/usr/. "$out/"
    runHook postInstall
  '';
  preFixup = ''
    gappsWrapperArgs+=(--prefix PATH : "${lib.makeBinPath [ xdg-utils desktop-file-utils ]}"
      --prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath runtimeLibraries}")
  '';
  postFixup = ''
    if [ -x "$out/bin/UrodLauncher" ]; then
      ln -s UrodLauncher "$out/bin/urod-launcher"
    fi
    test -x "$out/bin/urod-launcher"
    test -n "$(find "$out/share/applications" -name '*.desktop' -print -quit)"
  '';
  meta = {
    description = "UrodLauncher 2.0.0 Pre-Release Minecraft launcher";
    homepage = "https://github.com/Yozekkk/urod-launcher";
    license = lib.licenses.gpl3Only;
    platforms = [ "x86_64-linux" ];
    mainProgram = "urod-launcher";
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
  };
}
