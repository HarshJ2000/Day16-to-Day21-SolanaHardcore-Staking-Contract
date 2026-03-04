import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Day16ToDay21StakingProtocol } from "../target/types/day16_to_day21_staking_protocol";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { expect } from "chai";

describe("day16-to-day21-staking-protocol", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace
    .day16ToDay21StakingProtocol as Program<Day16ToDay21StakingProtocol>;

  const connection = provider.connection;
  const wallet = provider.wallet as anchor.Wallet;

  let stakingMint: anchor.web3.PublicKey;
  let userTokenAccount: anchor.web3.PublicKey;
  let stakingPoolPda: anchor.web3.PublicKey;
  let poolVault: anchor.web3.PublicKey;
  let userStakePda: anchor.web3.PublicKey;

  const rewardRate = new anchor.BN(1);

  it("Is initialized!", async () => {
    //**-----------  1. Create Mint  -------------**/
    stakingMint = await createMint(
      connection,
      wallet.payer,
      wallet.publicKey,
      null,
      6,
    );

    //**----------  2. Create User Token Account  ----------**/
    let userAta = await getOrCreateAssociatedTokenAccount(
      connection,
      wallet.payer,
      stakingMint,
      wallet.publicKey,
    );
    userTokenAccount = userAta.address;

    //**  3. Mint Tokens to User **/
    await mintTo(
      connection,
      wallet.payer,
      stakingMint,
      userTokenAccount,
      wallet.publicKey,
      1_000_000_000,
    );

    //**  4. Derive staking pool PDA  */
    [stakingPoolPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("staking_pool"), stakingMint.toBuffer()],
      program.programId,
    );

    //**  5. Initialize Staking Pool  **/
    await program.methods
      .initializeStakePool(rewardRate)
      .accounts({
        stakingPool: stakingPoolPda,
        vault: undefined,
        stakingMint,
        initializer: wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      } as any)
      .rpc();

    //**  Fetch Pool Vault from Pool Account  **/
    let poolAccount = await program.account.stakingPool.fetch(stakingPoolPda);
    poolVault = poolAccount.vault;

    //**  6. Derive User Stake PDA  **/
    [userStakePda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("user_stake"),
        stakingPoolPda.toBuffer(),
        wallet.publicKey.toBuffer(),
      ],
      program.programId,
    );

    //**  7. First Stake (100 Tokens)  **/
    await program.methods
      .stake(new anchor.BN(100_000_000))
      .accounts({
        stakingPool: stakingPoolPda,
        userStake: userStakePda,
        userTokenAccount,
        poolVault,
        user: wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      } as any)
      .rpc();

    //**  Wait 5 Seconds  **/
    await new Promise((resolve) => setTimeout(resolve, 5000));

    //**  8. Second Stake (50 Tokens)  **/
    await program.methods
      .stake(new anchor.BN(50_000_000))
      .accounts({
        stakingPool: stakingPoolPda,
        userStake: userStakePda,
        userTokenAccount,
        poolVault,
        user: wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      } as any)
      .rpc();

    //**  9. Fetch User Stake Account  **/
    const userStakeAccount = await program.account.userStake.fetch(
      userStakePda,
    );

    console.log("Reward Debt : ", userStakeAccount.rewardDebt.toString());
    console.log("Total Staked: ", userStakeAccount.amount.toString());

    expect(userStakeAccount.amount.toNumber()).to.equal(150_000_000);
    expect(userStakeAccount.rewardDebt.toNumber()).to.be.greaterThan(0);
  });
});
