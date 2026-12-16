#!/usr/bin/env bash
# Sets up the key that signs Android release builds (the .aab in android.yml, the APK in
# release.yml), and writes SEA_KEEPER_UPLOAD_* to $GITHUB_ENV for build.gradle.
# Reads ANDROID_UPLOAD_KEYSTORE_BASE64, STORE_PASSWORD, KEY_ALIAS and KEY_PASSWORD from the
# environment (the ANDROID_UPLOAD_* secrets). Without a keystore it makes a one-off key, so the
# build still installs but can't update an install from another build. See mobile/README.md.
set -euo pipefail
ks="$RUNNER_TEMP/release.jks"
rm -f "$ks"
if [ -n "$ANDROID_UPLOAD_KEYSTORE_BASE64" ]; then
  echo "$ANDROID_UPLOAD_KEYSTORE_BASE64" | base64 -d > "$ks"
  # Pasted secrets often end in a newline.
  KEY_ALIAS=$(printf '%s' "$KEY_ALIAS" | tr -d '[:space:]')
  STORE_PASSWORD=$(printf '%s' "$STORE_PASSWORD" | tr -d '\r\n')
  KEY_PASSWORD=$(printf '%s' "$KEY_PASSWORD" | tr -d '\r\n')
  # A keystore made by a newer Java than the build's (17) can use formats that Java can't
  # read. If so, a newer Java on the runner rewrites it in the older format Java 17 reads.
  if ! keytool -list -keystore "$ks" -storepass "$STORE_PASSWORD" > /dev/null 2>&1; then
    for home in $(env | sed -n 's/^JAVA_HOME_\([0-9]*\)_X64=\(.*\)/\1 \2/p' | sort -rn | cut -d' ' -f2-); do
      if "$home/bin/keytool" -list -keystore "$ks" -storepass "$STORE_PASSWORD" > /dev/null 2>&1; then
        echo "The keystore needs a newer Java: rewriting it with $home for the build."
        "$home/bin/keytool" -J-Dkeystore.pkcs12.legacy -importkeystore -noprompt \
          -srckeystore "$ks" -srcstorepass "$STORE_PASSWORD" \
          -destkeystore "$ks.legacy" -deststoretype PKCS12 -deststorepass "$STORE_PASSWORD" > /dev/null
        mv "$ks.legacy" "$ks"
        break
      fi
    done
  fi
  # Say which secret is wrong, instead of Gradle's "Failed to read key".
  if ! keytool -list -keystore "$ks" -storepass "$STORE_PASSWORD" > "$RUNNER_TEMP/keys.txt" 2>&1; then
    cat "$RUNNER_TEMP/keys.txt"
    # EOFException or "Invalid keystore format" means the file itself is cut short or wrong.
    echo "ANDROID_UPLOAD_KEYSTORE_BASE64 decodes to $(wc -c < "$ks") bytes (compare: wc -c upload.jks)."
    echo "::error::Can't open the keystore: check ANDROID_UPLOAD_KEYSTORE_BASE64 (base64 -w0 upload.jks) and ANDROID_UPLOAD_STORE_PASSWORD"
    exit 1
  fi
  grep -i 'keystore type' "$RUNNER_TEMP/keys.txt" || true
  if ! keytool -list -keystore "$ks" -storepass "$STORE_PASSWORD" -alias "$KEY_ALIAS" > /dev/null 2>&1; then
    echo "Keys in the keystore (their aliases are the names before the first comma):"
    grep -i 'PrivateKeyEntry' "$RUNNER_TEMP/keys.txt" || true
    echo "::error::No key named by ANDROID_UPLOAD_KEY_ALIAS in the keystore"
    exit 1
  fi
  if grep -qi 'keystore type: *pkcs12' "$RUNNER_TEMP/keys.txt"; then
    # PKCS12 (keytool's default since Java 9) locks the key with the store password.
    if [ "$KEY_PASSWORD" != "$STORE_PASSWORD" ]; then
      echo "::warning::ANDROID_UPLOAD_KEY_PASSWORD differs from the store password, but this PKCS12 keystore uses the store password for its key: using that. Set both secrets to the same value."
      KEY_PASSWORD=$STORE_PASSWORD
    fi
  elif ! keytool -certreq -keystore "$ks" -storepass "$STORE_PASSWORD" -alias "$KEY_ALIAS" \
      -keypass "$KEY_PASSWORD" -file /dev/null > /dev/null 2>&1; then
    echo "::error::ANDROID_UPLOAD_KEY_PASSWORD doesn't unlock the key"
    exit 1
  fi
  rm -f "$RUNNER_TEMP/keys.txt"
  echo "Signing with the upload key."
else
  # A one-off key: the APK installs, but can't update an install from another release.
  KEY_ALIAS=oneoff
  STORE_PASSWORD=$(openssl rand -hex 16)
  KEY_PASSWORD=$STORE_PASSWORD
  echo "::add-mask::$STORE_PASSWORD"
  keytool -genkeypair -keystore "$ks" -alias "$KEY_ALIAS" -keyalg RSA -keysize 2048 \
    -validity 10000 -storepass "$STORE_PASSWORD" -keypass "$KEY_PASSWORD" \
    -dname "CN=Sea Keeper test build"
  echo "No upload key secrets: signing with a one-off key."
fi
{
  echo "SEA_KEEPER_UPLOAD_KEYSTORE=$ks"
  echo "SEA_KEEPER_UPLOAD_STORE_PASSWORD=$STORE_PASSWORD"
  echo "SEA_KEEPER_UPLOAD_KEY_ALIAS=$KEY_ALIAS"
  echo "SEA_KEEPER_UPLOAD_KEY_PASSWORD=$KEY_PASSWORD"
} >> "$GITHUB_ENV"
