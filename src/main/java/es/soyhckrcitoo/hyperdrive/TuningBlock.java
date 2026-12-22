package es.soyhckrcitoo.hyperdrive;

import net.minecraft.block.Block;
import net.minecraft.block.BlockState;
import net.minecraft.entity.player.PlayerEntity;
import net.minecraft.item.DyeItem;
import net.minecraft.item.ItemStack;
import net.minecraft.item.Items;
import net.minecraft.text.Text;
import net.minecraft.util.ActionResult;
import net.minecraft.util.Hand;
import net.minecraft.util.hit.BlockHitResult;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.Box;
import net.minecraft.world.World;

import java.util.Comparator;
import java.util.List;

/** Tuning: dye = paint, iron = repair, diamond = engine upgrade, empty hand = stats. */
public class TuningBlock extends Block {
    public TuningBlock(Settings settings) { super(settings); }
    @Override public ActionResult onUse(BlockState state, World world, BlockPos pos, PlayerEntity player, Hand hand, BlockHitResult hit) {
        if (world.isClient) return ActionResult.SUCCESS;
        List<CarEntity> cars = world.getEntitiesByClass(CarEntity.class, new Box(pos).expand(9), c -> true);
        if (cars.isEmpty()) { player.sendMessage(Text.translatable("msg.moonhyperdrive.no_car"), true); return ActionResult.SUCCESS; }
        CarEntity car = cars.stream().min(Comparator.comparingDouble(c -> c.squaredDistanceTo(pos.getX(), pos.getY(), pos.getZ()))).orElseThrow();
        ItemStack held = player.getStackInHand(hand);
        if (held.getItem() instanceof DyeItem dye) {
            car.setPaint(dye.getColor().getFireworkColor());
            if (!player.isCreative()) held.decrement(1);
            player.sendMessage(Text.translatable("msg.moonhyperdrive.painted"), true);
        } else if (held.isOf(Items.IRON_INGOT)) {
            car.heal(30.0f);
            if (!player.isCreative()) held.decrement(1);
            player.sendMessage(Text.translatable("msg.moonhyperdrive.repaired", car.getHealth(), car.getMaxHealth()), true);
        } else if (held.isOf(Items.DIAMOND)) {
            if (car.upgrade() >= 3) { player.sendMessage(Text.translatable("msg.moonhyperdrive.max_upgrade"), true); return ActionResult.SUCCESS; }
            car.setUpgrade(car.upgrade() + 1);
            car.heal(10.0f);
            if (!player.isCreative()) held.decrement(1);
            player.sendMessage(Text.translatable("msg.moonhyperdrive.upgraded", car.upgrade()), true);
        } else {
            player.sendMessage(Text.translatable("msg.moonhyperdrive.stats",
                car.getHealth(), car.getMaxHealth(), car.upgrade(), car.flooded() ? "AHOGADO" : "OK"), false);
            player.sendMessage(Text.translatable("msg.moonhyperdrive.tuning_help"), false);
        }
        return ActionResult.SUCCESS;
    }
}
