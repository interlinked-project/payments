// Package purchases is what a seller and the operators share: purchases, each a
// fingerprint and a status. Nothing here names a buyer.
package purchases

import "context"

// Signer signs what an operator writes. Its Stellar account is the one the
// contract asks to approve.
type Signer interface {
	Signer() string // the public key in hex
	Sign(message []byte) []byte
}

// Status says whether a purchase still opens anything.
type Status int

const (
	Active Status = iota
	Cancelled
	Used // what can be used only once
)

// Purchase is one record.
type Purchase struct {
	Version     int
	Fingerprint [32]byte
	Status      Status
}

// Ledger is the purchases contract.
type Ledger interface {
	// Purchase says false when none has that fingerprint
	Purchase(ctx context.Context, fp [32]byte) (Purchase, bool, error)
	AddPurchase(
		ctx context.Context, who Signer, version int, fp [32]byte,
	) error
	SetStatus(
		ctx context.Context, who Signer, fp [32]byte, s Status,
	) error
}
