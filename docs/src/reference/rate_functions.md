# Rate functions (`utils.rate_functions`)

All rate functions of Manim CE 0.19.1, as curves of progress (vertical) over time (horizontal); the grey diagonal is `linear`. Their values are tested against Manim to 1e-12 (`tests/parity/fixtures/rate_functions.json`). Pass any of them with `.rate_func(rate_functions::NAME)`; parameterized variants are `NAME_with(t, ...)`.

Functions marked *overshoot* leave `[0, 1]` (`ease_*_back`, `ease_*_elastic`, `running_start`, `wiggle`).

### `linear`

![linear](images/rate_functions/linear.png)

### `smooth`

![smooth](images/rate_functions/smooth.png)

### `smoothstep`

![smoothstep](images/rate_functions/smoothstep.png)

### `smootherstep`

![smootherstep](images/rate_functions/smootherstep.png)

### `smoothererstep`

![smoothererstep](images/rate_functions/smoothererstep.png)

### `rush_into`

![rush_into](images/rate_functions/rush_into.png)

### `rush_from`

![rush_from](images/rate_functions/rush_from.png)

### `slow_into`

![slow_into](images/rate_functions/slow_into.png)

### `double_smooth`

![double_smooth](images/rate_functions/double_smooth.png)

### `there_and_back` *(overshoot)*

![there_and_back](images/rate_functions/there_and_back.png)

### `there_and_back_with_pause` *(overshoot)*

![there_and_back_with_pause](images/rate_functions/there_and_back_with_pause.png)

### `running_start` *(overshoot)*

![running_start](images/rate_functions/running_start.png)

### `wiggle` *(overshoot)*

![wiggle](images/rate_functions/wiggle.png)

### `lingering`

![lingering](images/rate_functions/lingering.png)

### `exponential_decay`

![exponential_decay](images/rate_functions/exponential_decay.png)

### `ease_in_sine`

![ease_in_sine](images/rate_functions/ease_in_sine.png)

### `ease_out_sine`

![ease_out_sine](images/rate_functions/ease_out_sine.png)

### `ease_in_out_sine`

![ease_in_out_sine](images/rate_functions/ease_in_out_sine.png)

### `ease_in_quad`

![ease_in_quad](images/rate_functions/ease_in_quad.png)

### `ease_out_quad`

![ease_out_quad](images/rate_functions/ease_out_quad.png)

### `ease_in_out_quad`

![ease_in_out_quad](images/rate_functions/ease_in_out_quad.png)

### `ease_in_cubic`

![ease_in_cubic](images/rate_functions/ease_in_cubic.png)

### `ease_out_cubic`

![ease_out_cubic](images/rate_functions/ease_out_cubic.png)

### `ease_in_out_cubic`

![ease_in_out_cubic](images/rate_functions/ease_in_out_cubic.png)

### `ease_in_quart`

![ease_in_quart](images/rate_functions/ease_in_quart.png)

### `ease_out_quart`

![ease_out_quart](images/rate_functions/ease_out_quart.png)

### `ease_in_out_quart`

![ease_in_out_quart](images/rate_functions/ease_in_out_quart.png)

### `ease_in_quint`

![ease_in_quint](images/rate_functions/ease_in_quint.png)

### `ease_out_quint`

![ease_out_quint](images/rate_functions/ease_out_quint.png)

### `ease_in_out_quint`

![ease_in_out_quint](images/rate_functions/ease_in_out_quint.png)

### `ease_in_expo`

![ease_in_expo](images/rate_functions/ease_in_expo.png)

### `ease_out_expo`

![ease_out_expo](images/rate_functions/ease_out_expo.png)

### `ease_in_out_expo`

![ease_in_out_expo](images/rate_functions/ease_in_out_expo.png)

### `ease_in_circ`

![ease_in_circ](images/rate_functions/ease_in_circ.png)

### `ease_out_circ`

![ease_out_circ](images/rate_functions/ease_out_circ.png)

### `ease_in_out_circ`

![ease_in_out_circ](images/rate_functions/ease_in_out_circ.png)

### `ease_in_back` *(overshoot)*

![ease_in_back](images/rate_functions/ease_in_back.png)

### `ease_out_back` *(overshoot)*

![ease_out_back](images/rate_functions/ease_out_back.png)

### `ease_in_out_back` *(overshoot)*

![ease_in_out_back](images/rate_functions/ease_in_out_back.png)

### `ease_in_elastic` *(overshoot)*

![ease_in_elastic](images/rate_functions/ease_in_elastic.png)

### `ease_out_elastic` *(overshoot)*

![ease_out_elastic](images/rate_functions/ease_out_elastic.png)

### `ease_in_out_elastic` *(overshoot)*

![ease_in_out_elastic](images/rate_functions/ease_in_out_elastic.png)

### `ease_in_bounce`

![ease_in_bounce](images/rate_functions/ease_in_bounce.png)

### `ease_out_bounce`

![ease_out_bounce](images/rate_functions/ease_out_bounce.png)

### `ease_in_out_bounce`

![ease_in_out_bounce](images/rate_functions/ease_in_out_bounce.png)

