# Hedge Fund — Backend & Frontend

Simple backend + frontend for the on-chain Solana Hedge Fund program  
`EVt7fqfahkpCDPVjgHK3A3AGJn61ghLNdZ36VCTwwSe5`

---

## Folder Structure

```
hedge-fund/app/
├── backend/
│   ├── server.js        ← Express API server
│   ├── idl.json         ← Program IDL
│   ├── package.json
│   └── .env.example     ← Copy to .env and fill in
└── frontend/
    └── index.html       ← Open directly in browser
```

---

## Backend Setup

```bash
cd hedge-fund/app/backend
npm install
cp .env.example .env    # edit if needed
npm start
# → http://localhost:3001
```

### API Endpoints

| Method | Route | Description |
|--------|-------|-------------|
| GET | `/api/health` | Health check |
| GET | `/api/cluster` | Slot & Solana version |
| GET | `/api/balance?address=` | SOL balance |
| GET | `/api/fund?address=` | Fund account data |
| GET | `/api/fund/pda?manager=&name=` | Derive fund PDA |
| GET | `/api/funds?manager=` | All funds by manager |
| GET | `/api/position?investor=&fund=` | Investor position |
| GET | `/api/position/pda?investor=&fund=` | Derive position PDA |
| GET | `/api/token-account?address=` | Token accounts by owner |
| POST | `/api/tx/initialize-fund` | Build init fund TX |
| POST | `/api/tx/deposit` | Build deposit TX |
| POST | `/api/tx/withdraw` | Build withdraw TX |
| POST | `/api/tx/execute-swap` | Build Jupiter swap TX |
| POST | `/api/tx/collect-fees` | Build collect fees TX |
| POST | `/api/tx/toggle-status` | Build toggle status TX |

---

## Frontend

Just open `frontend/index.html` in your browser (no build step needed).  
Make sure the backend is running on `localhost:3001` first.

### Tabs
- **🔍 Explorer** — Look up fund accounts and investor positions by PDA or address
- **🏦 Create Fund** — Build `initializeFund` transaction payload
- **💰 Deposit** — Build `deposit` TX + share price simulator
- **📤 Withdraw** — Build `withdraw` TX + withdrawal calculator
- **⚙️ Manager** — Execute swap (Jupiter), collect fees, toggle fund status
- **👛 Wallet** — SOL balance + token accounts lookup + full API reference

---

## How Transactions Work

The backend **builds the account/argument payload** — you still sign and send the transaction  
from your frontend wallet (Phantom, Backpack, etc.) using the `@coral-xyz/anchor` SDK:

```js
// Example using Anchor on the frontend
const program = new Program(idl, PROGRAM_ID, provider);

await program.methods
  .initializeFund(fundName, mgmtFeeBps, perfFeeBps, minDeposit, maxInvestors)
  .accounts({ ...accountsFromBackend })
  .rpc();
```

---

## Program Instructions

| Instruction | Who | Description |
|-------------|-----|-------------|
| `initializeFund` | Manager | Create fund + PDA vault |
| `deposit` | Investor | Deposit tokens, receive shares |
| `withdraw` | Investor | Redeem shares for tokens |
| `executeSwap` | Manager | Route trade via Jupiter V6 |
| `updateFundMetrics` | Manager | Update NAV / high-water mark |
| `collectManagementFees` | Manager | Claim time-weighted + perf fees |
| `closeInvestorPosition` | Manager | Emergency position close |
| `toggleFundStatus` | Manager | Pause / unpause fund |

---

## PDA Seeds

```
Fund:     ["fund",     manager_pubkey, fund_name_bytes]
Vault:    ["vault",    fund_pubkey]
Position: ["position", fund_pubkey,    investor_pubkey]
```
