// Package soroban is the purchases contract on Stellar.
package soroban

import (
	"context"
	"errors"

	"github.com/stellar/go/xdr"

	calls "github.com/interlinked-project/cms/modules/service/cms/soroban"

	"github.com/interlinked-project/payments/modules/service/purchases"
)

// Client reaches one deployed purchases contract.
type Client struct{ calls.Client }

var _ purchases.Ledger = (*Client)(nil)

func raw(b []byte) xdr.ScVal {
	v := xdr.ScBytes(b)
	return xdr.ScVal{Type: xdr.ScValTypeScvBytes, Bytes: &v}
}

func number(n int) xdr.ScVal {
	v := xdr.Uint32(n)
	return xdr.ScVal{Type: xdr.ScValTypeScvU32, U32: &v}
}

// operator is the signer's Stellar account, which the contract asks to approve.
func operator(who purchases.Signer) (xdr.ScVal, error) {
	var none xdr.ScVal
	address, err := calls.Address(who.Signer())
	if err != nil {
		return none, err
	}
	id, err := xdr.AddressToAccountId(address)
	if err != nil {
		return none, err
	}
	return xdr.ScVal{
		Type: xdr.ScValTypeScvAddress,
		Address: &xdr.ScAddress{
			Type: xdr.ScAddressTypeScAddressTypeAccount, AccountId: &id,
		},
	}, nil
}

func (c *Client) Purchase(
	ctx context.Context, fp [32]byte,
) (purchases.Purchase, bool, error) {
	p := purchases.Purchase{Fingerprint: fp}
	v, err := c.Read(ctx, "purchase", raw(fp[:]))
	if err != nil || v.Type == xdr.ScValTypeScvVoid {
		return p, false, err
	}
	version, status, err := record(v)
	p.Version, p.Status = version, status
	return p, err == nil, err
}

// record reads a Purchase as the contract answers it.
func record(v xdr.ScVal) (int, purchases.Status, error) {
	m, ok := v.GetMap()
	if !ok || m == nil {
		return 0, 0, errors.New("the contract did not answer a purchase")
	}
	numbers := map[string]int{}
	for _, e := range *m {
		name, _ := e.Key.GetSym()
		if n, ok := e.Val.GetU32(); ok {
			numbers[string(name)] = int(n)
		}
	}
	version, hasVersion := numbers["v"]
	status, hasStatus := numbers["status"]
	if !hasVersion || !hasStatus {
		return 0, 0, errors.New("the purchase has no version or status")
	}
	return version, purchases.Status(status), nil
}

func (c *Client) AddPurchase(
	ctx context.Context, who purchases.Signer, version int, fp [32]byte,
) error {
	op, err := operator(who)
	if err != nil {
		return err
	}
	return c.Invoke(ctx, who, "add_purchase", op, number(version), raw(fp[:]))
}

func (c *Client) SetStatus(
	ctx context.Context, who purchases.Signer, fp [32]byte, s purchases.Status,
) error {
	op, err := operator(who)
	if err != nil {
		return err
	}
	return c.Invoke(ctx, who, "set_status", op, raw(fp[:]), number(int(s)))
}
