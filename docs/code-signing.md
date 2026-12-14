# Code signing

Release builds sign themselves once the secrets below exist in the repository
(Settings > Secrets and variables > Actions). Until then everything builds exactly as before:
the Windows files are unsigned and the macOS app is signed ad hoc. Pull request builds never
sign, even when the secrets exist.

## Windows: Azure Artifact Signing

`release.yml` signs `sea-keeper.exe` before it goes into the zip and the MSI, then signs the
MSI, using [`azure/artifact-signing-action`](https://github.com/Azure/artifact-signing-action)
with a SHA-256 digest and Microsoft's timestamp server. A last step checks both signatures
with `Get-AuthenticodeSignature` and fails the build if either isn't valid.

| Kind | Name | Value |
|---|---|---|
| Variable | `ARTIFACT_SIGNING_ENDPOINT` | The region's endpoint, e.g. `https://eus.codesigning.azure.net/` |
| Variable | `ARTIFACT_SIGNING_ACCOUNT` | The Artifact Signing account name |
| Variable | `ARTIFACT_SIGNING_PROFILE` | The certificate profile name |
| Secret | `AZURE_TENANT_ID` | Directory (tenant) ID of the App Registration |
| Secret | `AZURE_CLIENT_ID` | Application (client) ID of the App Registration |
| Secret | `AZURE_CLIENT_SECRET` | A client secret of the App Registration |

Signing turns on when both `AZURE_CLIENT_SECRET` and `ARTIFACT_SIGNING_ACCOUNT` are set. The App
Registration needs the **Artifact Signing Certificate Profile Signer** role on the account.

Renewals: the client secret expires (pick the longest expiry Azure allows and put a reminder in
the calendar), and the identity validation must be renewed every two years. The certificates
themselves are short-lived and renew on their own; timestamping keeps old signatures valid.

SmartScreen still warns about a new file until it has built up reputation. Signing every
release with the same identity is what builds it. If a signed release keeps warning, it can be
submitted for review at <https://www.microsoft.com/wdsi/filesubmission> as a software developer.

## macOS: Developer ID and notarization

`packaging/macos/make-dmg.sh` signs the app with the hardened runtime and a secure timestamp,
signs the DMG, sends it to Apple's notary service, waits for the answer, staples the ticket to
the DMG and checks it with `spctl`. If Apple rejects it, the build fails and prints Apple's log.
The `dmg` job imports the certificate into a temporary keychain and deletes it afterwards.

| Kind | Name | Value |
|---|---|---|
| Secret | `MACOS_CERT_P12` | The Developer ID Application certificate and its private key, exported as `.p12` and base64-encoded |
| Secret | `MACOS_CERT_PASSWORD` | The password chosen when exporting the `.p12` |
| Secret | `APPLE_API_KEY_P8` | The App Store Connect API key file (`AuthKey_XXXX.p8`), pasted as text |
| Secret | `APPLE_API_KEY_ID` | The key's ID (the `XXXX` part) |
| Secret | `APPLE_API_ISSUER_ID` | The Issuer ID shown above the keys list in App Store Connect |

`MACOS_CERT_P12` alone turns on signing; with the three `APPLE_API_*` secrets too, the DMG is
also notarized. Signing without notarizing still gets a Gatekeeper warning, so set all five.

To run the same thing on a Mac, set `MACOS_SIGN_IDENTITY` (e.g.
`"Developer ID Application: Your Name (TEAMID)"`) and the `APPLE_API_KEY_PATH`,
`APPLE_API_KEY_ID` and `APPLE_API_ISSUER_ID` environment variables before calling the script.

Only the DMG is notarized. The per-chip `.tar.gz` archives keep the plain binary, which
Gatekeeper still blocks on first launch when it came from a browser download.

The Developer ID certificate lasts five years; the Apple Developer Program membership must stay
paid for notarization to keep working (apps notarized earlier keep running).

## Checking a release

- Windows: right-click the MSI or `sea-keeper.exe` > Properties > Digital Signatures, or
  `Get-AuthenticodeSignature .\sea-keeper.exe` in PowerShell.
- macOS: `spctl -a -vv -t open --context context:primary-signature sea-keeper-*.dmg` should say
  `accepted` and `source=Notarized Developer ID`; after installing,
  `spctl -a -vv "/Applications/Sea Keeper.app"`.
