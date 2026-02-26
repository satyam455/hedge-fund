const { PublicKey } = require("@solana/web3.js");
const { TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, Token } = require("@solana/spl-token");

// Wrap the logic in an async IIFE so we can use await
(async () => {
    // Fund PDA (replace with your actual Fund PDA if different)
    const fundPDA = new PublicKey("FWEpPzktXEhLWzyPk4aCCEYTbfEayg97oySZbqJDTdfM");

    // Mints for the tokens you want to swap
    const SOL_MINT = new PublicKey("So11111111111111111111111111111111111111112");
    const USDC_MINT = new PublicKey("Es9vMFrzaCER9X3vGk5V4F1kVZc5t5eZtV9K3rF5c9p");

    // Source ATA (SOL) – associated token account owned by the Fund PDA
    const sourceATA = await Token.getAssociatedTokenAddress(
        ASSOCIATED_TOKEN_PROGRAM_ID,
        TOKEN_PROGRAM_ID,
        SOL_MINT,
        fundPDA
    );

    // Destination ATA (USDC) – associated token account owned by the Fund PDA
    const destATA = await Token.getAssociatedTokenAddress(
        ASSOCIATED_TOKEN_PROGRAM_ID,
        TOKEN_PROGRAM_ID,
        USDC_MINT,
        fundPDA
    );

    console.log("Source Token Account:", sourceATA.toBase58());
    console.log("Destination Token Account:", destATA.toBase58());
})();
