#!/usr/bin/env bash
# Make the local code-signing identity once, on the build Mac (CR18 SG1–SG3; book 11 decision 4).
#
#   tools/release/make_signing_identity.sh          prints what --run will do; changes nothing
#   tools/release/make_signing_identity.sh --run    makes it (once; macOS asks for your password)
#
# Every release signed with this identity has the same designated requirement
# (identifier "com.loorenz.sessionmanager" and certificate leaf = H"<certificate hash>"), so macOS knows each new
# version as the same app: the keychain's saved keys stop asking after the first signed version ("Always Allow").
# An ad hoc signature's requirement is its code hash, new with every build, which is why every build asked again.
# The work Mac needs neither the certificate nor its trust. Making the identity again (a new certificate) brings the
# questions back once. The name is PSM_SIGNING_IDENTITY, default "Session Manager Local Signing". Nothing is written
# but the login keychain; the temporary files are removed.
set -euo pipefail

identity="${PSM_SIGNING_IDENTITY:-Session Manager Local Signing}"
run=0
case "${1:-}" in
  "") ;;
  --run) run=1 ;;
  *)
    echo "usage: tools/release/make_signing_identity.sh [--run]" >&2
    exit 2
    ;;
esac

has_identity() {
  security find-identity -v -p codesigning 2>/dev/null | grep -F -q "\"$identity\""
}

if [ "$run" -eq 0 ]; then
  cat <<EOF
This is what --run will do (nothing has been changed):
  1. Stop if the code-signing identity "$identity" already exists (security find-identity -v -p codesigning).
  2. Make a self-signed code-signing certificate and key with /usr/bin/openssl (CN "$identity",
     extended key usage codeSigning, valid 10 years), in a temporary folder.
  3. Import them into your login keychain, letting codesign use the key (security import … -T /usr/bin/codesign).
  4. Trust the certificate for code signing (security add-trusted-cert -r trustRoot -p codeSign):
     macOS asks for your password.
  5. Sign a temporary copy of /usr/bin/true once with it: macOS asks whether codesign may use the key;
     choose "Always Allow", so later release builds never stop to ask.
  6. Check that the identity is listed, remove the temporary files, and say "Signing identity ready: $identity".
Run it with --run once on the build Mac. Release builds then use it (tools/release/release.sh).
EOF
  exit 0
fi

if has_identity; then
  echo "Signing identity \"$identity\" already exists; nothing to do."
  exit 0
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

cat >"$tmp/cert.cnf" <<EOF
[ req ]
distinguished_name = dn
x509_extensions = ext
prompt = no
[ dn ]
CN = $identity
[ ext ]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
subjectKeyIdentifier = hash
EOF

echo "Making the certificate and key…"
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 3650 \
  -config "$tmp/cert.cnf" -keyout "$tmp/key.pem" -out "$tmp/cert.pem" 2>/dev/null

# A throwaway password for the temporary PKCS#12 file only (LibreSSL's PKCS#12 imports into the keychain).
PSM_P12_PASS="$(/usr/bin/openssl rand -hex 16)"
export PSM_P12_PASS
/usr/bin/openssl pkcs12 -export -inkey "$tmp/key.pem" -in "$tmp/cert.pem" -name "$identity" \
  -out "$tmp/identity.p12" -passout env:PSM_P12_PASS

login_keychain="$(security login-keychain | sed -e 's/^[[:space:]]*"//' -e 's/"[[:space:]]*$//')"
echo "Importing into the login keychain…"
security import "$tmp/identity.p12" -k "$login_keychain" -f pkcs12 -P "$PSM_P12_PASS" -T /usr/bin/codesign >/dev/null
unset PSM_P12_PASS

echo "Trusting it for code signing (macOS asks for your password)…"
security add-trusted-cert -r trustRoot -p codeSign -k "$login_keychain" "$tmp/cert.pem"

echo "Signing a test program once (choose \"Always Allow\" when macOS asks about codesign)…"
cp /usr/bin/true "$tmp/true"
codesign --force --sign "$identity" "$tmp/true"

if ! has_identity; then
  echo "The identity \"$identity\" is not listed as a valid code-signing identity. Open Keychain Access, check the certificate's trust (Code Signing: Always Trust) and run this again." >&2
  exit 1
fi
echo "Signing identity ready: $identity"
