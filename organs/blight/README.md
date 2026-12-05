# Death Knight Blight

Blight is the automated software asset factory for Death Knight. It runs declared engineering jobs, verifies them, packages deliverables, hashes each package, and records assets in a SQLite inventory.

## Run locally

From the repository root:

    PYTHONPATH=organs/blight python -m unittest discover -s organs/blight/tests -v
    PYTHONPATH=organs/blight python -m blight.cli
    PYTHONPATH=organs/blight python -m blight.cli --inventory

The initial manifest packages the Blight engine itself as a self-hosting product candidate. The catalog price is USD 49.00 as a starting configuration. It does not create a Stripe product or payment link unless explicitly enabled.

## Stripe publication

Set a Stripe secret in the environment and explicitly opt in:

    export STRIPE_SECRET_KEY=sk_test_...
    PYTHONPATH=organs/blight python -m blight.cli --publish-stripe

This creates a Stripe Product, Price, and Payment Link with idempotency keys. Use a test-mode key first. Never commit API keys. For GitHub Actions, add the STRIPE_SECRET_KEY repository secret. Set the BLIGHT_PUBLISH_STRIPE repository variable to true only after validating the test-mode flow. Manual workflow dispatch can also opt in.

A payment link is not proof of a sale. Paid revenue must be reconciled against Stripe payment events and payouts.

## Job execution boundary

jobs.json declares commands as argument arrays. Blight does not invoke a shell, and only these executable names are accepted: python, python3, cargo, zig, cmake, ctest, make, and ninja. Commands run from the repository root with a minimal environment, no stdin, captured output, and a timeout. Deliverable paths must remain inside the repository.

Only add trusted build/test commands. A malicious build tool or compromised dependency can still execute code with the CI runner's permissions. Use least-privilege runners and pin third-party actions to reviewed commit SHAs before production use.

## Automation

.github/workflows/blight.yml runs daily and on manual dispatch. It tests the engine, executes the declared job manifest, and uploads packages as workflow artifacts. This is a scheduled batch worker, not continuous compute.

## Current limits

- This is a deterministic build/test/package worker, not an autonomous coding model. It does not invent product code or scrape arbitrary websites.
- The current catalog contains the Blight engine itself as its first packaging target.
- Stripe publication is opt-in and requires the user's Stripe secret. No Stripe account connection or key was available when this component was authored.
- Customer delivery, refunds, tax, license enforcement, webhook reconciliation, and payouts are not implemented.
- Robotics design jobs can be added to the manifest after the Destro and Isaac integration branches are integrated. This worker does not authorize physical motion, procurement, or safety overrides.
- A build, listing, or payment link is not revenue. Revenue means a successfully paid Stripe transaction and eventual payout.
