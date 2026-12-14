STELLAR_NETWORK ?= testnet
# pay has no admin: this key only pays the fees of the upload and the deploy.
# Give the name of a Stellar CLI identity. Never write a secret seed in this file.
DEPLOYER_SOURCE ?= pay-deployer
# Where the platform's 5% goes. Set once at deploy; there is no setter.
PLATFORM_ADDRESS ?= $(shell stellar keys address pay-platform)
# Circle's assets on testnet (from `stellar contract id asset`). Other networks: set both.
EURC_ADDRESS ?= CCUUDM434BMZMYWYDITHFXHDMIVTGGD6T2I5UKNX5BSLXLW7HVR4MCGZ
USDC_ADDRESS ?= CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA
CONTRACT_ADDRESS ?=
SELLER ?=

WASM_PATH := .\target\wasm32v1-none\release\pay_contract.wasm
WASM_PATH_OPTIMIZED := .\target\wasm32v1-none\release\pay_contract.optimized.wasm

build:
	stellar contract build

optimize: build
	stellar contract optimize --wasm $(WASM_PATH)

# A new release is a new contract: deploy again, never upgrade.
deploy: optimize
	stellar contract deploy --wasm $(WASM_PATH_OPTIMIZED) \
			 --network $(STELLAR_NETWORK) \
			 --source-account $(DEPLOYER_SOURCE) \
			 -- --platform $(PLATFORM_ADDRESS) --usdc $(USDC_ADDRESS) --eurc $(EURC_ADDRESS)

# The platform's classic account needs trustlines to receive EURC and USDC.
platform_trustlines:
	stellar tx new change-trust --network $(STELLAR_NETWORK) --source-account pay-platform \
			 --line EURC:GB3Q6QDZYTHWT7E5PVS3W7FUT5GVAFC5KSZFFLPU25GO7VTC3NM2ZTVO
	stellar tx new change-trust --network $(STELLAR_NETWORK) --source-account pay-platform \
			 --line USDC:GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5

rule:
	$(if $(SELLER),,$(error set SELLER))
	stellar contract invoke --network $(STELLAR_NETWORK) --source-account $(DEPLOYER_SOURCE) \
			 --id $(CONTRACT_ADDRESS) --send=no -- rule --seller $(SELLER)

count:
	$(if $(SELLER),,$(error set SELLER))
	stellar contract invoke --network $(STELLAR_NETWORK) --source-account $(DEPLOYER_SOURCE) \
			 --id $(CONTRACT_ADDRESS) --send=no -- count --seller $(SELLER)

receipt:
	$(if $(SELLER),,$(error set SELLER))
	stellar contract invoke --network $(STELLAR_NETWORK) --source-account $(DEPLOYER_SOURCE) \
			 --id $(CONTRACT_ADDRESS) --send=no -- receipt --seller $(SELLER) --number $(N)

unit_test:
	cargo test
