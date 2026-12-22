package es.soyhckrcitoo.hyperdrive;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.itemgroup.v1.FabricItemGroup;
import net.fabricmc.fabric.api.object.builder.v1.entity.FabricDefaultAttributeRegistry;
import net.fabricmc.fabric.api.object.builder.v1.entity.FabricEntityTypeBuilder;
import net.minecraft.block.AbstractBlock;
import net.minecraft.block.Block;
import net.minecraft.entity.EntityDimensions;
import net.minecraft.entity.EntityType;
import net.minecraft.entity.SpawnGroup;
import net.minecraft.item.*;
import net.minecraft.registry.Registries;
import net.minecraft.registry.Registry;
import net.minecraft.sound.BlockSoundGroup;
import net.minecraft.text.Text;
import net.minecraft.util.Identifier;

import java.util.EnumMap;
import java.util.Map;

public class MoonHyperDrive implements ModInitializer {
    public static final String MOD_ID = "moonhyperdrive";
    public static final EntityType<CarEntity> CAR = Registry.register(Registries.ENTITY_TYPE,
        new Identifier(MOD_ID, "car"),
        FabricEntityTypeBuilder.create(SpawnGroup.MISC, CarEntity::new)
            .dimensions(EntityDimensions.fixed(1.9f, 1.1f)).trackRangeBlocks(96).build());
    public static final Map<CarType, Item> CAR_ITEMS = new EnumMap<>(CarType.class);
    public static Block TUNING_BLOCK;
    public static Item GARAGE_ITEM;

    @Override public void onInitialize() {
        FabricDefaultAttributeRegistry.register(CAR, CarEntity.createAttributes());
        for (CarType t : CarType.values()) {
            Item item = new CarItem(t, new Item.Settings().maxCount(1));
            CAR_ITEMS.put(t, Registry.register(Registries.ITEM, new Identifier(MOD_ID, t.id), item));
        }
        TUNING_BLOCK = Registry.register(Registries.BLOCK, new Identifier(MOD_ID, "tuning_station"),
            new TuningBlock(AbstractBlock.Settings.create().strength(3.0f).sounds(BlockSoundGroup.METAL).luminance(s -> 8)));
        Registry.register(Registries.ITEM, new Identifier(MOD_ID, "tuning_station"),
            new BlockItem(TUNING_BLOCK, new Item.Settings()));
        GARAGE_ITEM = Registry.register(Registries.ITEM, new Identifier(MOD_ID, "garage_spawner"),
            new GarageItem(new Item.Settings().maxCount(1)));
        Registry.register(Registries.ITEM_GROUP, new Identifier(MOD_ID, "main"),
            FabricItemGroup.builder().displayName(Text.translatable("itemGroup.moonhyperdrive.main"))
                .icon(() -> new ItemStack(CAR_ITEMS.get(CarType.LYKAN)))
                .entries((ctx, entries) -> {
                    CAR_ITEMS.values().forEach(entries::add);
                    entries.add(GARAGE_ITEM);
                    entries.add(TUNING_BLOCK);
                }).build());
    }
}
