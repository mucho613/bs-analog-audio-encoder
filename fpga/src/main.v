module top (
    input wire clock,
    output wire uart_tx,
    input wire uart_rx,
    output led,
    output output_pin
);

assign uart_tx = uart_rx;
assign led = uart_rx;
assign output_pin = uart_rx;

endmodule