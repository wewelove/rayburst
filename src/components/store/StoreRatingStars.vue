<script setup lang="ts">
/** @fileoverview Star rating display and input for store repositories. */
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { NIcon, NTooltip } from 'naive-ui'
import { StarOutline, Star } from '@vicons/ionicons5'

const props = defineProps<{
  /** Current rating value (0–5). */
  value: number
  /** Number of ratings behind the average. */
  count?: number
  /** Whether the stars are interactive. */
  editable?: boolean
  /** Currently selected draft rating (0–5). */
  draft?: number
  /** Emitted when the user picks a new rating. */
  onSelect?: (rating: number) => void
}>()

const emit = defineEmits<{ (e: 'select', rating: number): void }>()

const { t } = useI18n()
const hover = ref<number | null>(null)

const displayValue = computed(() => hover.value ?? props.draft ?? props.value)

function starFilled(index: number): boolean {
  return displayValue.value >= index + 0.5
}

function starHalf(index: number): boolean {
  return displayValue.value >= index && displayValue.value < index + 0.5
}

function select(rating: number): void {
  if (!props.editable) return
  hover.value = null
  emit('select', rating)
}

function setHover(index: number | null): void {
  if (!props.editable) return
  hover.value = index
}
</script>

<template>
  <div class="store-rating" :class="{ editable }" role="group" aria-label="Rating">
    <span v-if="count" class="store-rating-count">({{ count }})</span>
    <div class="store-rating-stars">
      <NTooltip
        v-for="(_, index) in 5"
        :key="index"
        :disabled="!editable"
        placement="top"
        :content="editable ? t('store.rate-as', { stars: index + 1 }) : undefined"
      >
        <template #trigger>
          <span
            class="store-rating-star"
            :class="{ filled: starFilled(index), half: starHalf(index), hover: editable ? hover === index + 1 : false }"
            :aria-label="`${index + 1} of 5`"
            :tabindex="editable ? 0 : -1"
            role="button"
            :aria-pressed="editable ? displayValue === index + 1 : false"
            @mouseenter="setHover(index + 1)"
            @mouseleave="setHover(null)"
            @click="select(index + 1)"
          >
            <NIcon :size="18" aria-hidden="true">
              <component :is="starFilled(index) ? Star : StarOutline" />
            </NIcon>
          </span>
        </template>
      </NTooltip>
    </div>
    <span v-if="!editable && count" class="store-rating-average">{{ value.toFixed(1) }}</span>
  </div>
</template>

<style scoped>
.store-rating {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 14px;
  color: var(--m3-on-surface-variant);
}
.store-rating.editable {
  cursor: pointer;
}
.store-rating-count {
  font-size: 12px;
  margin-left: 4px;
}
.store-rating-stars {
  display: inline-flex;
  gap: 2px;
}
.store-rating-star {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  color: var(--m3-outline);
  transition: color 120ms ease;
  cursor: default;
}
.store-rating.editable .store-rating-star {
  cursor: pointer;
}
.store-rating.editable .store-rating-star:hover,
.store-rating.editable .store-rating-star.hover {
  color: var(--m3-warning);
}
.store-rating-star.filled {
  color: var(--m3-warning);
}
.store-rating-star.half {
  position: relative;
  color: var(--m3-outline);
}
.store-rating-star.half::after {
  content: '';
  position: absolute;
  inset: 0;
  width: 50%;
  color: var(--m3-warning);
  mask-image: linear-gradient(to right, black 50%, transparent 50%);
}
.store-rating-average {
  font-variant-numeric: tabular-nums;
}
</style>
