module top (
    input wire clock,
    output wire uart_tx,
    input wire uart_rx,
    output wire led,
    output wire output_pin
);

wire pll_clock;
wire pll_locked;
reg [5:0] subcarrier_div = 6'd0;
wire subcarrier_out;

subcarrier_pll pll (
    .clock_in(clock),
    .clock_out(pll_clock),
    .locked(pll_locked)
);

always @(posedge pll_clock) begin
    if (!pll_locked) begin
        subcarrier_div <= 6'd0;
    end else if (subcarrier_div == 6'd32) begin
        subcarrier_div <= 6'd0;
    end else begin
        subcarrier_div <= subcarrier_div + 6'd1;
    end
end

assign subcarrier_out = pll_locked && (subcarrier_div < 6'd16);

assign uart_tx = uart_rx;
assign led = subcarrier_out;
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
