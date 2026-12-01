function doPost(e) {
  const sheet = SpreadsheetApp.getActiveSpreadsheet().getActiveSheet();
  const data = JSON.parse(e.postData.contents);

  if (sheet.getLastRow() === 0) {
    sheet.appendRow([
      "Timestamp",
      "Block Number",
      "Axis",
      "Axis ID",
      "Entropy Score",
      "State Root",
      "Monad Tx Hash"
    ]);
  }

  sheet.appendRow([
    new Date().toISOString(),
    data.block_number,
    data.axis,
    data.axis_id,
    data.entropy_score,
    data.state_root,
    data.tx_hash || "DRY_RUN"
  ]);

  return ContentService
    .createTextOutput(JSON.stringify({ status: "committed", epoch_block: data.block_number }))
    .setMimeType(ContentService.MimeType.JSON);
}
