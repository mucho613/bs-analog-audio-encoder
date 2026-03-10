module top (
    input wire clock,
    output wire uart_tx,
    input wire uart_rx,
    output wire led,
    output wire output_pin
);

wire pll_clock;
wire pll_locked;
reg [7:0] phase_counter = 8'd0;
reg [1:0] symbol_bits = 2'b00;
reg [7:0] carrier_phase = 8'd0;
reg [7:0] phase_delta;
reg [7:0] output_phase;
wire subcarrier_out;
reg [31:0] symbol_accumulator = 32'd0;
wire [32:0] symbol_accumulator_sum;
wire symbol_tick;

reg uart_rx_meta = 1'b1;
reg uart_rx_sync = 1'b1;
reg uart_rx_prev = 1'b1;
reg uart_busy = 1'b0;
reg [5:0] uart_clk_div = 6'd0;
reg [3:0] uart_bit_index = 4'd0;
reg [7:0] uart_shift = 8'd0;
reg [7:0] byte_fifo [0:1023];
reg [10:0] fifo_wr_ptr = 11'd0;
reg [10:0] fifo_rd_ptr = 11'd0;
reg fifo_overflow = 1'b0;
reg sync_lost = 1'b0;
reg [7:0] rx_frame_index = 8'd0;
reg [7:0] tx_frame_index = 8'd0;
reg [7:0] symbol_byte = 8'd0;
reg [1:0] symbol_index = 2'd0;
reg symbol_active = 1'b0;

localparam [7:0] PHASE_MODULUS = 8'd132;
localparam [7:0] PHASE_STEP = 8'd4;
localparam [7:0] PHASE_HALF_TURN = 8'd66;
localparam [5:0] UART_CLKS_PER_BIT = 6'd63;
localparam [5:0] UART_HALF_BIT = 6'd31;
localparam [31:0] SYMBOL_RATE_INC = 32'd23270087;
localparam [7:0] FRAME_LAST_BYTE_INDEX = 8'd255;

function [7:0] dqpsk_phase_delta;
    input [1:0] symbol;
    begin
        case (symbol)
            2'b00: dqpsk_phase_delta = 8'd0;
            2'b01: dqpsk_phase_delta = 8'd33;
            2'b11: dqpsk_phase_delta = 8'd66;
            default: dqpsk_phase_delta = 8'd99;
        endcase
    end
endfunction

function [1:0] symbol_from_byte;
    input [7:0] byte_value;
    input [1:0] index;
    begin
        case (index)
            2'd0: symbol_from_byte = {byte_value[6], byte_value[7]};
            2'd1: symbol_from_byte = {byte_value[4], byte_value[5]};
            2'd2: symbol_from_byte = {byte_value[2], byte_value[3]};
            default: symbol_from_byte = {byte_value[0], byte_value[1]};
        endcase
    end
endfunction

function [7:0] phase_add_modulus;
    input [7:0] phase_value;
    input [7:0] delta_value;
    reg [8:0] phase_sum;
    begin
        phase_sum = phase_value + delta_value;
        if (phase_sum >= PHASE_MODULUS) begin
            phase_add_modulus = phase_sum - PHASE_MODULUS;
        end else begin
            phase_add_modulus = phase_sum[7:0];
        end
    end
endfunction

wire fifo_empty = (fifo_wr_ptr == fifo_rd_ptr);
wire fifo_full = (fifo_wr_ptr[10] != fifo_rd_ptr[10]) && (fifo_wr_ptr[9:0] == fifo_rd_ptr[9:0]);

assign symbol_accumulator_sum = {1'b0, symbol_accumulator} + {1'b0, SYMBOL_RATE_INC};
assign symbol_tick = symbol_accumulator_sum[32];

subcarrier_pll pll (
    .clock_in(clock),
    .clock_out(pll_clock),
    .locked(pll_locked)
);

always @(posedge pll_clock) begin
    if (!pll_locked) begin
        phase_counter <= 8'd0;
        uart_rx_meta <= 1'b1;
        uart_rx_sync <= 1'b1;
        uart_rx_prev <= 1'b1;
        uart_busy <= 1'b0;
        uart_clk_div <= 6'd0;
        uart_bit_index <= 4'd0;
        uart_shift <= 8'd0;
        symbol_bits <= 2'b00;
        carrier_phase <= 8'd0;
        symbol_accumulator <= 32'd0;
        fifo_wr_ptr <= 11'd0;
        fifo_rd_ptr <= 11'd0;
        fifo_overflow <= 1'b0;
        sync_lost <= 1'b0;
        rx_frame_index <= 8'd0;
        tx_frame_index <= 8'd0;
        symbol_byte <= 8'd0;
        symbol_index <= 2'd0;
        symbol_active <= 1'b0;
    end else begin
        uart_rx_meta <= uart_rx;
        uart_rx_sync <= uart_rx_meta;
        uart_rx_prev <= uart_rx_sync;
        symbol_accumulator <= symbol_accumulator_sum[31:0];

        if (phase_counter >= (PHASE_MODULUS - PHASE_STEP)) begin
            phase_counter <= phase_counter - (PHASE_MODULUS - PHASE_STEP);
        end else begin
            phase_counter <= phase_counter + PHASE_STEP;
        end

        if (!uart_busy) begin
            if (uart_rx_prev && !uart_rx_sync) begin
                uart_busy <= 1'b1;
                uart_clk_div <= UART_HALF_BIT;
                uart_bit_index <= 4'd0;
                uart_shift <= 8'd0;
            end
        end else if (uart_clk_div != 6'd0) begin
            uart_clk_div <= uart_clk_div - 6'd1;
        end else begin
            uart_clk_div <= UART_CLKS_PER_BIT - 6'd1;

            if (uart_bit_index == 4'd0) begin
                if (uart_rx_sync) begin
                    uart_busy <= 1'b0;
                end else begin
                    uart_bit_index <= 4'd1;
                end
            end else if (uart_bit_index <= 4'd8) begin
                uart_shift <= {uart_rx_sync, uart_shift[7:1]};
                uart_bit_index <= uart_bit_index + 4'd1;
            end else begin
                uart_busy <= 1'b0;
                uart_bit_index <= 4'd0;

                if (uart_rx_sync) begin
                    if (!fifo_full) begin
                        byte_fifo[fifo_wr_ptr[9:0]] <= uart_shift;
                        fifo_wr_ptr <= fifo_wr_ptr + 11'd1;

                        if (rx_frame_index == FRAME_LAST_BYTE_INDEX) begin
                            rx_frame_index <= 8'd0;
                        end else begin
                            rx_frame_index <= rx_frame_index + 8'd1;
                        end
                    end else begin
                        fifo_overflow <= 1'b1;
                    end
                end else begin
                    sync_lost <= 1'b1;
                end
            end
        end

        if (symbol_tick) begin
            if (symbol_active) begin
                symbol_bits <= symbol_from_byte(symbol_byte, symbol_index);
                carrier_phase <= phase_add_modulus(carrier_phase, dqpsk_phase_delta(symbol_from_byte(symbol_byte, symbol_index)));

                if (symbol_index == 2'd3) begin
                    symbol_index <= 2'd0;
                    symbol_active <= 1'b0;
                end else begin
                    symbol_index <= symbol_index + 2'd1;
                end
            end else if (!fifo_empty) begin
                symbol_byte <= byte_fifo[fifo_rd_ptr[9:0]];
                fifo_rd_ptr <= fifo_rd_ptr + 11'd1;
                symbol_bits <= symbol_from_byte(byte_fifo[fifo_rd_ptr[9:0]], 2'd0);
                carrier_phase <= phase_add_modulus(carrier_phase, dqpsk_phase_delta(symbol_from_byte(byte_fifo[fifo_rd_ptr[9:0]], 2'd0)));
                symbol_index <= 2'd1;
                symbol_active <= 1'b1;

                if (tx_frame_index == FRAME_LAST_BYTE_INDEX) begin
                    tx_frame_index <= 8'd0;
                end else begin
                    tx_frame_index <= tx_frame_index + 8'd1;
                end
            end
        end
    end
end

always @* begin
    phase_delta = dqpsk_phase_delta(symbol_bits);

    output_phase = phase_counter + carrier_phase;
    if (output_phase >= PHASE_MODULUS) begin
        output_phase = output_phase - PHASE_MODULUS;
    end
end

assign subcarrier_out = pll_locked && (output_phase < PHASE_HALF_TURN);

assign uart_tx = uart_rx;
assign led = fifo_overflow || sync_lost;
assign output_pin = subcarrier_out;

endmodule

module subcarrier_pll (
    input wire clock_in,
    output wire clock_out,
    output wire locked
);

rPLL #(
    .FCLKIN("27"),
    .IDIV_SEL(0),
    .FBDIV_SEL(6),
    .ODIV_SEL(4),
    .DYN_IDIV_SEL("false"),
    .DYN_FBDIV_SEL("false"),
    .DYN_ODIV_SEL("false"),
    .PSDA_SEL("0000"),
    .DUTYDA_SEL("1000"),
    .CLKOUT_BYPASS("false"),
    .CLKOUTP_BYPASS("false"),
    .CLKOUTD_BYPASS("true"),
    .DEVICE("GW2AR-18")
) pll_inst (
    .CLKOUT(clock_out),
    .LOCK(locked),
    .CLKOUTP(),
    .CLKOUTD(),
    .CLKOUTD3(),
    .RESET(1'b0),
    .RESET_P(1'b0),
    .CLKIN(clock_in),
    .CLKFB(1'b0),
    .FBDSEL(6'b000000),
    .IDSEL(6'b000000),
    .ODSEL(6'b000000),
    .PSDA(4'b0000),
    .DUTYDA(4'b0000),
    .FDLY(4'b0000)
);

endmodule
