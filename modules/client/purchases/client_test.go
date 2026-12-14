package purchases

import (
	"context"
	"testing"

	"github.com/interlinked-project/payments/modules/service/purchases"
)

type memory map[[32]byte]purchases.Purchase

func (m memory) Purchase(
	_ context.Context, fp [32]byte,
) (purchases.Purchase, bool, error) {
	p, ok := m[fp]
	return p, ok, nil
}

func (m memory) AddPurchase(
	_ context.Context, _ purchases.Signer, v int, fp [32]byte,
) error {
	m[fp] = purchases.Purchase{Version: v, Fingerprint: fp}
	return nil
}

func (m memory) SetStatus(
	_ context.Context, _ purchases.Signer, fp [32]byte, s purchases.Status,
) error {
	p := m[fp]
	p.Status = s
	m[fp] = p
	return nil
}

func TestACodeIsGoodWhileItsPurchaseIsActive(t *testing.T) {
	ctx := t.Context()
	o := Operator{Ledger: memory{}, Item: "site"}
	code := purchases.NewCode()
	good := func(want bool) {
		t.Helper()
		if got, err := o.Active(ctx, code); err != nil || got != want {
			t.Fatal(got, err)
		}
	}

	good(false)
	if err := o.Record(ctx, code); err != nil {
		t.Fatal(err)
	}
	good(true)
	if err := o.SetStatus(ctx, code, purchases.Used); err != nil {
		t.Fatal(err)
	}
	good(false)
	if got, err := o.Active(ctx, "nonsense"); got || err != nil {
		t.Fatal(got, err)
	}
}
