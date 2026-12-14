// Package purchases is the client: an appointed operator records purchases, and
// asks whether a buyer's code is still good. What a good code opens is the
// calling program's business.
package purchases

import (
	"context"

	"github.com/interlinked-project/payments/modules/service/purchases"
)

// Operator acts for one seller.
type Operator struct {
	Ledger purchases.Ledger
	Me     purchases.Signer // needed only to write
	Item   string           // what is sold, by any id
}

// Record writes a purchase, after the caller has checked that it was paid.
func (o Operator) Record(ctx context.Context, code string) error {
	fp, err := purchases.Fingerprint(code, o.Item)
	if err != nil {
		return err
	}
	return o.Ledger.AddPurchase(ctx, o.Me, purchases.Version, fp)
}

// SetStatus cancels a purchase, or marks it used.
func (o Operator) SetStatus(
	ctx context.Context, code string, s purchases.Status,
) error {
	fp, err := purchases.Fingerprint(code, o.Item)
	if err != nil {
		return err
	}
	return o.Ledger.SetStatus(ctx, o.Me, fp, s)
}

// Active says whether the code belongs to a purchase that is still good.
func (o Operator) Active(ctx context.Context, code string) (bool, error) {
	fp, err := purchases.Fingerprint(code, o.Item)
	if err != nil {
		return false, nil // not a code at all
	}
	p, found, err := o.Ledger.Purchase(ctx, fp)
	return err == nil && found && p.Status == purchases.Active, err
}
