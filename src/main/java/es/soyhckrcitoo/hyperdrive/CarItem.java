package es.soyhckrcitoo.hyperdrive;

import net.minecraft.entity.player.PlayerEntity;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.item.ItemUsageContext;
import net.minecraft.server.world.ServerWorld;
import net.minecraft.util.ActionResult;
import net.minecraft.util.math.BlockPos;

public class CarItem extends Item {
    private final CarType type;
    public CarItem(CarType type, Settings settings) { super(settings); this.type = type; }
    @Override public ActionResult useOnBlock(ItemUsageContext ctx) {
        if (ctx.getWorld() instanceof ServerWorld world) {
            BlockPos pos = ctx.getBlockPos().offset(ctx.getSide());
            CarEntity car = MoonHyperDrive.CAR.create(world);
            if (car == null) return ActionResult.FAIL;
            car.setCarType(this.type);
            car.refreshPositionAndAngles(pos.getX() + 0.5, pos.getY() + 0.1, pos.getZ() + 0.5,
                ctx.getPlayer() != null ? ctx.getPlayer().getYaw() : 0, 0);
            world.spawnEntity(car);
            PlayerEntity p = ctx.getPlayer();
            if (p != null && !p.isCreative()) ctx.getStack().decrement(1);
        }
        return ActionResult.SUCCESS;
    }
}
