require("dotenv").config();
const express = require("express");
const cors = require("cors");
const { Connection, PublicKey, clusterApiUrl } = require("@solana/web3.js");
const { AnchorProvider, Program, BN, web3 } = require("@coral-xyz/anchor");
const idl = require("./idl.json");

const app = express();
app.use(cors());
app.use(express.json());

// ─── Solana Connection ────────────────────────────────────────────────────────
const PROGRAM_ID = new PublicKey(
    process.env.PROGRAM_ID || "3YsDwRCoX2wFpou2c2dwdfN9xH1SJfBvtfP9onSe3SuT"
);
const RPC_URL = process.env.SOLANA_RPC_URL || "https://api.testnet.solana.com";
const connection = new Connection(RPC_URL, "confirmed");

// ─── Helper: derive PDAs ──────────────────────────────────────────────────────
async function deriveFundPDA(managerPubkey, fundName) {
    const [fundPDA, fundBump] = await PublicKey.findProgramAddress(
        [
            Buffer.from("fund"),
            managerPubkey.toBuffer(),
            Buffer.from(fundName),
        ],
        PROGRAM_ID
    );
    return { fundPDA, fundBump };
}

async function deriveVaultPDA(fundPDA) {
    const [vaultPDA, vaultBump] = await PublicKey.findProgramAddress(
        [Buffer.from("vault"), fundPDA.toBuffer()],
        PROGRAM_ID
    );
    return { vaultPDA, vaultBump };
}

async function deriveInvestorPositionPDA(fundPDA, investorPubkey) {
    const [positionPDA, positionBump] = await PublicKey.findProgramAddress(
        [
            Buffer.from("position"),
            fundPDA.toBuffer(),
            investorPubkey.toBuffer(),
        ],
        PROGRAM_ID
    );
    return { positionPDA, positionBump };
}

// ─── Helper: determine token program ─────────────────────────────────────────
async function getTokenProgramForMint(mintAddress) {
    try {
        const info = await connection.getAccountInfo(new PublicKey(mintAddress));
        if (!info) return "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
        return info.owner.toBase58();
    } catch (e) {
        return "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    }
}

// ═══════════════════════════════════════════════════════════════
//  ROUTES
// ═══════════════════════════════════════════════════════════════

// ── Root ──────────────────────────────────────────────────────
app.get("/", (req, res) => {
    res.send(`<!DOCTYPE html>
<html><head><title>Hedge Fund API</title>
<style>
  body{font-family:monospace;background:#090e1a;color:#e6edf8;padding:2rem}
  h1{color:#4f8ef7} a{color:#00e5a0} code{background:#141f35;padding:2px 6px;border-radius:4px}
  li{margin:6px 0} .get{color:#00e5a0} .post{color:#a259ff}
</style></head><body>
<h1>⬡ Hedge Fund API</h1>
<p>Program: <code>${PROGRAM_ID.toBase58()}</code> &nbsp;|&nbsp; RPC: <code>${RPC_URL}</code></p>
<hr style="border-color:#1e3057;margin:1rem 0">
<h3>GET Routes</h3>
<ul>
  <li><span class="get">GET</span> <a href="/api/health">/api/health</a></li>
  <li><span class="get">GET</span> <a href="/api/cluster">/api/cluster</a></li>
  <li><span class="get">GET</span> <code>/api/balance?address=&lt;pubkey&gt;</code></li>
  <li><span class="get">GET</span> <code>/api/fund?address=&lt;pda&gt;</code> or <code>?manager=&amp;name=</code></li>
  <li><span class="get">GET</span> <code>/api/fund/pda?manager=&lt;pubkey&gt;&amp;name=&lt;name&gt;</code></li>
  <li><span class="get">GET</span> <code>/api/funds?manager=&lt;pubkey&gt;</code></li>
  <li><span class="get">GET</span> <code>/api/position?investor=&lt;pubkey&gt;&amp;fund=&lt;pda&gt;</code></li>
  <li><span class="get">GET</span> <code>/api/position/pda?investor=&lt;pubkey&gt;&amp;fund=&lt;pda&gt;</code></li>
  <li><span class="get">GET</span> <code>/api/token-account?address=&lt;pubkey&gt;</code></li>
</ul>
<h3>POST Routes (returns transaction account/arg payload)</h3>
<ul>
  <li><span class="post">POST</span> <code>/api/tx/initialize-fund</code></li>
  <li><span class="post">POST</span> <code>/api/tx/deposit</code></li>
  <li><span class="post">POST</span> <code>/api/tx/withdraw</code></li>
  <li><span class="post">POST</span> <code>/api/tx/execute-swap</code></li>
  <li><span class="post">POST</span> <code>/api/tx/collect-fees</code></li>
  <li><span class="post">POST</span> <code>/api/tx/toggle-status</code></li>
</ul>
</body></html>`);
});

// ── Health check ──────────────────────────────────────────────
app.get("/api/health", (req, res) => {
    res.json({ status: "ok", rpc: RPC_URL, program: PROGRAM_ID.toBase58() });
});

// ── Get cluster info ──────────────────────────────────────────
app.get("/api/cluster", async (req, res) => {
    try {
        const version = await connection.getVersion();
        const slot = await connection.getSlot();
        res.json({ rpc: RPC_URL, version, slot });
    } catch (e) {
        res.status(500).json({ error: e.message });
    }
});

// ── Derive Fund PDA ───────────────────────────────────────────
// GET /api/fund/pda?manager=<pubkey>&name=<fund_name>
app.get("/api/fund/pda", async (req, res) => {
    try {
        const { manager, name } = req.query;
        if (!manager || !name)
            return res.status(400).json({ error: "manager and name are required" });

        const managerKey = new PublicKey(manager);
        const { fundPDA, fundBump } = await deriveFundPDA(managerKey, name);
        const { vaultPDA, vaultBump } = await deriveVaultPDA(fundPDA);

        res.json({
            fundPDA: fundPDA.toBase58(),
            fundBump,
            vaultPDA: vaultPDA.toBase58(),
            vaultBump,
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Fetch Fund Account ────────────────────────────────────────
// GET /api/fund?manager=<pubkey>&name=<fund_name>
app.get("/api/fund", async (req, res) => {
    try {
        const { manager, name, address } = req.query;

        let fundPDA;
        if (address) {
            fundPDA = new PublicKey(address);
        } else if (manager && name) {
            const managerKey = new PublicKey(manager);
            ({ fundPDA } = await deriveFundPDA(managerKey, name));
        } else {
            return res
                .status(400)
                .json({ error: "provide address OR (manager + name)" });
        }

        const accountInfo = await connection.getAccountInfo(fundPDA);
        if (!accountInfo) {
            return res.status(404).json({ error: "Fund account not found" });
        }

        res.json({
            address: fundPDA.toBase58(),
            lamports: accountInfo.lamports,
            owner: accountInfo.owner.toBase58(),
            dataLength: accountInfo.data.length,
            data: accountInfo.data.toString("base64"),
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Fetch all funds by manager ────────────────────────────────
// GET /api/funds?manager=<pubkey>
app.get("/api/funds", async (req, res) => {
    try {
        const { manager } = req.query;
        if (!manager)
            return res.status(400).json({ error: "manager pubkey required" });

        // getProgramAccounts filtered by manager (first 8+32 bytes: discriminator + manager pubkey)
        const managerKey = new PublicKey(manager);
        const accounts = await connection.getProgramAccounts(PROGRAM_ID, {
            filters: [
                { dataSize: 8 + 32 + 54 + 2 + 2 + 8 + 2 + 2 + 8 + 8 + 8 + 8 + 1 + 8 + 1 + 1 }, // Fund::LEN = 143
                {
                    memcmp: {
                        offset: 8, // skip 8-byte discriminator
                        bytes: managerKey.toBase58(),
                    },
                },
            ],
        });

        res.json({
            manager: manager,
            count: accounts.length,
            accounts: accounts.map((a) => ({
                address: a.pubkey.toBase58(),
                lamports: a.account.lamports,
                dataBase64: a.account.data.toString("base64"),
            })),
        });
    } catch (e) {
        res.status(500).json({ error: e.message });
    }
});

// ── Investor Position ─────────────────────────────────────────
// GET /api/position?investor=<pubkey>&fund=<fundAddress>
app.get("/api/position", async (req, res) => {
    try {
        const { investor, fund } = req.query;
        if (!investor || !fund)
            return res.status(400).json({ error: "investor and fund are required" });

        const investorKey = new PublicKey(investor);
        const fundKey = new PublicKey(fund);
        const { positionPDA } = await deriveInvestorPositionPDA(fundKey, investorKey);

        const accountInfo = await connection.getAccountInfo(positionPDA);
        if (!accountInfo) {
            return res.status(404).json({ error: "Investor position not found" });
        }

        res.json({
            address: positionPDA.toBase58(),
            lamports: accountInfo.lamports,
            dataLength: accountInfo.data.length,
            data: accountInfo.data.toString("base64"),
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Derive Investor Position PDA ──────────────────────────────
// GET /api/position/pda?investor=<pubkey>&fund=<fundAddress>
app.get("/api/position/pda", async (req, res) => {
    try {
        const { investor, fund } = req.query;
        if (!investor || !fund)
            return res.status(400).json({ error: "investor and fund are required" });

        const investorKey = new PublicKey(investor);
        const fundKey = new PublicKey(fund);
        const { positionPDA, positionBump } = await deriveInvestorPositionPDA(fundKey, investorKey);

        res.json({
            positionPDA: positionPDA.toBase58(),
            positionBump,
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Build Initialize Fund Transaction ────────────────────────
// GET  /api/tx/initialize-fund  → shows required fields
// POST /api/tx/initialize-fund  → builds the TX payload
app.get("/api/tx/initialize-fund", (req, res) => {
    res.json({
        method: "POST",
        description: "Build an initializeFund transaction payload",
        requiredBody: {
            manager: "Manager wallet public key",
            baseMint: "Token mint address the fund will accept",
            fundName: "Fund name (max 50 chars)",
            managementFeeBps: "Annual management fee in bps (max 1000 = 10%)",
            performanceFeeBps: "Performance fee in bps (max 3000 = 30%)",
            minDeposit: "Minimum deposit in token base units",
            maxInvestors: "Maximum number of investors allowed",
        },
        example: {
            manager: "YourWalletPublicKeyHere",
            baseMint: "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
            fundName: "Alpha Growth Fund",
            managementFeeBps: 200,
            performanceFeeBps: 2000,
            minDeposit: 1000000,
            maxInvestors: 100,
        },
    });
});
app.post("/api/tx/initialize-fund", async (req, res) => {
    try {
        const {
            manager,
            baseMint,
            fundName,
            managementFeeBps,
            performanceFeeBps,
            minDeposit,
            maxInvestors,
        } = req.body;

        if (!manager || !baseMint || !fundName)
            return res.status(400).json({ error: "manager, baseMint, fundName required" });

        const managerKey = new PublicKey(manager);
        const baseMintKey = new PublicKey(baseMint);
        const { fundPDA } = await deriveFundPDA(managerKey, fundName);
        const { vaultPDA } = await deriveVaultPDA(fundPDA);

        const tokenProgram = await getTokenProgramForMint(baseMint);

        // Build instruction data as guidance for frontend
        res.json({
            instruction: "initializeFund",
            accounts: {
                fund: fundPDA.toBase58(),
                fundVault: vaultPDA.toBase58(),
                baseMint: baseMintKey.toBase58(),
                manager: managerKey.toBase58(),
                systemProgram: web3.SystemProgram.programId.toBase58(),
                tokenProgram,
                rent: web3.SYSVAR_RENT_PUBKEY.toBase58(),
            },
            args: {
                fundName,
                managementFeeBps: Number(managementFeeBps),
                performanceFeeBps: Number(performanceFeeBps),
                minDeposit: Number(minDeposit),
                maxInvestors: Number(maxInvestors),
            },
            programId: PROGRAM_ID.toBase58(),
            note: "Sign and send this transaction from the frontend with your Solana wallet.",
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Build Deposit Transaction ─────────────────────────────────
app.get("/api/tx/deposit", (req, res) => {
    res.json({
        method: "POST",
        description: "Build a deposit transaction payload",
        requiredBody: {
            investor: "Investor wallet public key",
            investorTokenAccount: "Investor's token account for the base mint",
            fundAddress: "Fund PDA address",
            baseMint: "Token mint address",
            amount: "Amount to deposit in token base units",
        },
        example: { investor: "...", investorTokenAccount: "...", fundAddress: "...", baseMint: "...", amount: 1000000 },
    });
});
app.post("/api/tx/deposit", async (req, res) => {
    try {
        const { investor, investorTokenAccount, fundAddress, baseMint, amount } = req.body;

        if (!investor || !investorTokenAccount || !fundAddress || !baseMint || !amount)
            return res.status(400).json({ error: "All fields required" });

        const investorKey = new PublicKey(investor);
        const fundKey = new PublicKey(fundAddress);

        // Explicit validation to help catch 0xbbf errors early:
        const fundInfo = await connection.getAccountInfo(fundKey);
        if (!fundInfo) {
            return res.status(400).json({ error: "The provided Fund Address does not exist. Did you use the correct Fund PDA? Check the Explorer tab." });
        }
        if (fundInfo.owner.toBase58() !== PROGRAM_ID.toBase58()) {
            return res.status(400).json({ error: "The provided Fund Address exists but is not owned by the Hedge Fund program. You likely entered the wrong address." });
        }

        const { vaultPDA } = await deriveVaultPDA(fundKey);
        const { positionPDA } = await deriveInvestorPositionPDA(fundKey, investorKey);

        const tokenProgram = await getTokenProgramForMint(baseMint);

        res.json({
            instruction: "deposit",
            accounts: {
                fund: fundKey.toBase58(),
                fundVault: vaultPDA.toBase58(),
                investorPosition: positionPDA.toBase58(),
                investorTokenAccount,
                investor: investorKey.toBase58(),
                baseMint,
                systemProgram: web3.SystemProgram.programId.toBase58(),
                tokenProgram,
            },
            args: { amount: Number(amount) },
            programId: PROGRAM_ID.toBase58(),
            note: "Sign and send this transaction from the frontend with your Solana wallet.",
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Build Withdraw Transaction ────────────────────────────────
app.get("/api/tx/withdraw", (req, res) => {
    res.json({
        method: "POST",
        description: "Build a withdraw transaction payload",
        requiredBody: {
            investor: "Investor wallet public key",
            investorTokenAccount: "Investor's token account to receive tokens",
            fundAddress: "Fund PDA address",
            baseMint: "Token mint address",
            shares: "Number of shares to redeem",
        },
        example: { investor: "...", investorTokenAccount: "...", fundAddress: "...", baseMint: "...", shares: 500000 },
    });
});
app.post("/api/tx/withdraw", async (req, res) => {
    try {
        const { investor, investorTokenAccount, fundAddress, baseMint, shares } = req.body;

        if (!investor || !investorTokenAccount || !fundAddress || !baseMint || !shares)
            return res.status(400).json({ error: "All fields required" });

        const investorKey = new PublicKey(investor);
        const fundKey = new PublicKey(fundAddress);
        const { vaultPDA } = await deriveVaultPDA(fundKey);
        const { positionPDA } = await deriveInvestorPositionPDA(fundKey, investorKey);

        const tokenProgram = await getTokenProgramForMint(baseMint);

        res.json({
            instruction: "withdraw",
            accounts: {
                fund: fundKey.toBase58(),
                fundVault: vaultPDA.toBase58(),
                investorPosition: positionPDA.toBase58(),
                investorTokenAccount,
                investor: investorKey.toBase58(),
                baseMint,
                tokenProgram,
            },
            args: { shares: Number(shares) },
            programId: PROGRAM_ID.toBase58(),
            note: "Sign and send this transaction from the frontend with your Solana wallet.",
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Build Execute Swap Transaction ───────────────────────────
app.get("/api/tx/execute-swap", (req, res) => {
    res.json({
        method: "POST",
        description: "Build a Jupiter swap transaction (manager only)",
        requiredBody: {
            manager: "Fund manager wallet public key",
            fundAddress: "Fund PDA address",
            sourceTokenAccount: "Token account to swap FROM",
            destinationTokenAccount: "Token account to swap INTO",
            amountIn: "Amount to swap in base units",
            minimumAmountOut: "Minimum acceptable output (slippage guard)",
        },
        note: "Get swapData from Jupiter /v6/swap-instructions API first",
        example: { manager: "...", fundAddress: "...", sourceTokenAccount: "...", destinationTokenAccount: "...", amountIn: 1000000, minimumAmountOut: 950000 },
    });
});
app.post("/api/tx/execute-swap", async (req, res) => {
    try {
        const {
            manager,
            fundAddress,
            sourceTokenAccount,
            destinationTokenAccount,
            amountIn,
            minimumAmountOut,
        } = req.body;

        if (!manager || !fundAddress || !sourceTokenAccount || !destinationTokenAccount)
            return res.status(400).json({ error: "All fields required" });

        const fundKey = new PublicKey(fundAddress);
        const { vaultPDA } = await deriveVaultPDA(fundKey);

        res.json({
            instruction: "executeSwap",
            accounts: {
                fund: fundKey.toBase58(),
                fundVault: vaultPDA.toBase58(),
                sourceTokenAccount,
                destinationTokenAccount,
                fundManager: manager,
                jupiterProgram: "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4",
                tokenProgram: "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
            },
            args: {
                amountIn: Number(amountIn),
                minimumAmountOut: Number(minimumAmountOut),
                swapData: "0x... (get from Jupiter quote API)",
            },
            programId: PROGRAM_ID.toBase58(),
            note: "Get swap_data from Jupiter /v6/swap-instructions API first, then sign and send.",
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Build Toggle Fund Status Transaction ──────────────────────
app.get("/api/tx/toggle-status", (req, res) => {
    res.json({
        method: "POST",
        description: "Build a toggleFundStatus transaction (manager only — pauses/unpauses fund)",
        requiredBody: { manager: "Fund manager wallet public key", fundAddress: "Fund PDA address" },
        example: { manager: "...", fundAddress: "..." },
    });
});
app.post("/api/tx/toggle-status", async (req, res) => {
    try {
        const { manager, fundAddress } = req.body;
        if (!manager || !fundAddress)
            return res.status(400).json({ error: "manager and fundAddress required" });

        res.json({
            instruction: "toggleFundStatus",
            accounts: {
                fund: fundAddress,
                manager: manager,
            },
            args: {},
            programId: PROGRAM_ID.toBase58(),
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Build Collect Fees Transaction ───────────────────────────
app.get("/api/tx/collect-fees", (req, res) => {
    res.json({
        method: "POST",
        description: "Build a collectManagementFees transaction (manager only)",
        requiredBody: {
            manager: "Fund manager wallet public key",
            managerTokenAccount: "Manager's token account to receive fees",
            fundAddress: "Fund PDA address",
            baseMint: "Token mint address",
        },
        example: { manager: "...", managerTokenAccount: "...", fundAddress: "...", baseMint: "..." },
    });
});
app.post("/api/tx/collect-fees", async (req, res) => {
    try {
        const { manager, managerTokenAccount, fundAddress, baseMint } = req.body;
        if (!manager || !managerTokenAccount || !fundAddress || !baseMint)
            return res.status(400).json({ error: "All fields required" });

        const fundKey = new PublicKey(fundAddress);
        const { vaultPDA } = await deriveVaultPDA(fundKey);

        const tokenProgram = await getTokenProgramForMint(baseMint);

        res.json({
            instruction: "collectManagementFees",
            accounts: {
                fund: fundKey.toBase58(),
                fundVault: vaultPDA.toBase58(),
                managerTokenAccount,
                manager,
                baseMint,
                tokenProgram,
            },
            args: {},
            programId: PROGRAM_ID.toBase58(),
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── SOL Balance ──────────────────────────────────────────────
// GET /api/balance?address=<pubkey>
app.get("/api/balance", async (req, res) => {
    try {
        const { address } = req.query;
        if (!address) return res.status(400).json({ error: "address required" });
        const pubkey = new PublicKey(address);
        const lamports = await connection.getBalance(pubkey);
        res.json({ address, lamports, sol: lamports / 1e9 });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Get Token Account Info ────────────────────────────────────
// GET /api/token-account?address=<pubkey>
app.get("/api/token-account", async (req, res) => {
    try {
        const { address } = req.query;
        if (!address) return res.status(400).json({ error: "address required" });
        const pubkey = new PublicKey(address);
        const tokenAccounts = await connection.getTokenAccountsByOwner(pubkey, {
            programId: new PublicKey("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"),
        });
        res.json({
            owner: address,
            accounts: tokenAccounts.value.map((a) => ({
                address: a.pubkey.toBase58(),
                lamports: a.account.lamports,
                dataBase64: a.account.data.toString("base64"),
            })),
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── Get Swap ATAs Helper ────────────────────────────────────
// GET /api/swap-atas?fundPda=<address>&fromMint=<address>&toMint=<address>
app.get("/api/swap-atas", async (req, res) => {
    try {
        const { fundPda, fromMint, toMint } = req.query;
        if (!fundPda || !fromMint || !toMint) return res.status(400).json({ error: "fundPda, fromMint, and toMint required" });

        const TOKEN_PROGRAM_ID = new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
        const ASSOCIATED_TOKEN_PROGRAM_ID = new PublicKey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

        const fundKey = new PublicKey(fundPda);
        const fromMintKey = new PublicKey(fromMint);
        const toMintKey = new PublicKey(toMint);

        const sourceATA = PublicKey.findProgramAddressSync(
            [fundKey.toBuffer(), TOKEN_PROGRAM_ID.toBuffer(), fromMintKey.toBuffer()],
            ASSOCIATED_TOKEN_PROGRAM_ID
        )[0];

        const destATA = PublicKey.findProgramAddressSync(
            [fundKey.toBuffer(), TOKEN_PROGRAM_ID.toBuffer(), toMintKey.toBuffer()],
            ASSOCIATED_TOKEN_PROGRAM_ID
        )[0];

        res.json({
            fundPda,
            fromMint,
            toMint,
            sourceTokenAccount: sourceATA.toBase58(),
            destinationTokenAccount: destATA.toBase58()
        });
    } catch (e) {
        res.status(400).json({ error: e.message });
    }
});

// ── 404 fallback ──────────────────────────────────────────────
app.use((req, res) => res.status(404).json({ error: "Route not found" }));

// ─── Start Server ─────────────────────────────────────────────
const PORT = process.env.PORT || 3001;
app.listen(PORT, () => {
    console.log(`\n🚀  Hedge Fund Backend running on http://localhost:${PORT}`);
    console.log(`📡  RPC Endpoint : ${RPC_URL}`);
    console.log(`🔑  Program ID   : ${PROGRAM_ID.toBase58()}\n`);

    console.log(`Available routes:`);
    console.log(`  GET  /api/health`);
    console.log(`  GET  /api/cluster`);
    console.log(`  GET  /api/balance?address=`);
    console.log(`  GET  /api/fund?address= OR ?manager=&name=`);
    console.log(`  GET  /api/fund/pda?manager=&name=`);
    console.log(`  GET  /api/funds?manager=`);
    console.log(`  GET  /api/position?investor=&fund=`);
    console.log(`  GET  /api/position/pda?investor=&fund=`);
    console.log(`  GET  /api/token-account?address=`);
    console.log(`  POST /api/tx/initialize-fund`);
    console.log(`  POST /api/tx/deposit`);
    console.log(`  POST /api/tx/withdraw`);
    console.log(`  POST /api/tx/execute-swap`);
    console.log(`  POST /api/tx/toggle-status`);
    console.log(`  POST /api/tx/collect-fees`);
});
