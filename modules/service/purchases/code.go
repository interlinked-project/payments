package purchases

import (
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"errors"
)

// Version is written beside each fingerprint made this way, so that another
// kind can live beside it.
const Version = 1

const codeSize = 31

// NewCode is the secret a buyer keeps. Only its fingerprint is written down.
func NewCode() string {
	raw := make([]byte, codeSize)
	rand.Read(raw)
	return base64.RawURLEncoding.EncodeToString(raw)
}

// Fingerprint ties a code to what was bought, such as the seller's id for it.
func Fingerprint(code, item string) ([32]byte, error) {
	raw, err := base64.RawURLEncoding.DecodeString(code)
	if err != nil || len(raw) != codeSize {
		return [32]byte{}, errors.New("not a purchase code")
	}
	return sha256.Sum256(append(raw, item...)), nil
}
