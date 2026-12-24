The program around a game on Android. `MainActivity.java` shows the page of the website export in
full screen. `stubs/` holds the few names of Android it uses, only so that it compiles without the
Android tools. The finished program is `assets/android/classes.dex`; you only need `build.ps1`
after a change in `MainActivity.java`:

    powershell tools/android/build.ps1 -D8 <folder with r8.jar>
