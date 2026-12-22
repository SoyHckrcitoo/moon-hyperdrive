package es.soyhckrcitoo.hyperdrive;

import net.minecraft.block.Blocks;
import net.minecraft.entity.player.PlayerEntity;
import net.minecraft.item.Item;
import net.minecraft.item.ItemUsageContext;
import net.minecraft.text.Text;
import net.minecraft.util.ActionResult;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.Direction;
import net.minecraft.world.World;

/** Spawns an 11x6x11 garage with a tuning station inside. */
public class GarageItem extends Item {
    public GarageItem(Settings settings) { super(settings); }
    @Override public ActionResult useOnBlock(ItemUsageContext ctx) {
        World world = ctx.getWorld();
        if (world.isClient) return ActionResult.SUCCESS;
        BlockPos origin = ctx.getBlockPos().offset(ctx.getSide());
        Direction facing = ctx.getPlayer() != null ? ctx.getPlayer().getHorizontalFacing() : Direction.NORTH;
        Direction right = facing.rotateYClockwise();
        for (int x = -5; x <= 5; x++) for (int z = 0; z <= 10; z++) for (int y = 0; y <= 5; y++) {
            BlockPos p = origin.offset(right, x).offset(facing, z).up(y);
            boolean floor = y == 0, roof = y == 5;
            boolean wall = x == -5 || x == 5 || z == 10 || (z == 0 && (x < -2 || x > 2));
            boolean door = z == 0 && x >= -2 && x <= 2 && y <= 3;
            if (floor) world.setBlockState(p, Blocks.POLISHED_BLACKSTONE.getDefaultState());
            else if (roof) world.setBlockState(p, Blocks.BLACK_CONCRETE.getDefaultState());
            else if (door) world.setBlockState(p, Blocks.AIR.getDefaultState());
            else if (wall) world.setBlockState(p, (y == 3 ? Blocks.TINTED_GLASS : Blocks.GRAY_CONCRETE).getDefaultState());
            else if (world.getBlockState(p).isReplaceable()) world.setBlockState(p, Blocks.AIR.getDefaultState());
        }
        for (int x : new int[]{-3, 0, 3}) for (int z : new int[]{2, 5, 8})
            world.setBlockState(origin.offset(right, x).offset(facing, z).up(4), Blocks.SEA_LANTERN.getDefaultState());
        world.setBlockState(origin.offset(right, -4).offset(facing, 9).up(1), MoonHyperDrive.TUNING_BLOCK.getDefaultState());
        world.setBlockState(origin.offset(right, 4).offset(facing, 9).up(1), Blocks.CRAFTING_TABLE.getDefaultState());
        world.setBlockState(origin.offset(right, 4).offset(facing, 8).up(1), Blocks.CHEST.getDefaultState());
        PlayerEntity p = ctx.getPlayer();
        if (p != null) {
            p.sendMessage(Text.translatable("msg.moonhyperdrive.garage"), false);
            if (!p.isCreative()) ctx.getStack().decrement(1);
        }
        return ActionResult.SUCCESS;
    }
}
