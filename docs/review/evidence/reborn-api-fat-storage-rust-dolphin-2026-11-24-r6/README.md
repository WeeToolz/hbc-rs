# FAT storage APIs in Dolphin

The production `fat-storage-api` acceptance case passed in Dolphin 2609a. The runner used an isolated profile with Wii SD folder sync and a private FAT fixture at `Load/WiiSDSync/acceptance`. It mounted `Volume::Sd` through `FatStorage` and called the production storage APIs.

The case checks the `sd:` prefix; path existence, directory, and file-size queries; bounded buffer reads; a persistent file handle; directory enumeration; missing-file and invalid-path behavior; idempotent directory creation and file/directory collision handling; ZIP extraction with and without progress callbacks; expected extracted file sizes; the safe no-op result for rename recovery when paths refer to different directories; directory rename; PNG screenshot save and readback; recursive app-folder deletion with nested files; recursive directory deletion with files; and unmount.

The archive input is `tests/fixtures/wiiload-app.zip` (SHA-256 `a29961ae3c8059b50de4e1fe08aff403ca13b2b680e3a5dfe3f1c191f23a611b`). The acceptance DOL SHA-256 is `68eea283d8aa18f42818227daee8235938b046da99ab79e89f045d356bb48584`; see `build.json` and `result.json`.

This is Dolphin evidence only. It does not verify physical SD media, IOS DMA/cache behavior, hot-plug, or failure recovery on Wii. The recovery API test checks only the distinct-directory no-op case; recovery of true aliases remains unverified. Earlier failed attempts are retained in the adjacent run directories.
