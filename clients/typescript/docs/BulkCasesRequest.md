
# BulkCasesRequest


## Properties

Name | Type
------------ | -------------
`action` | string
`case_ids` | Array&lt;string&gt;
`clear_suite` | boolean
`custom_field_values` | [Array&lt;SetCustomFieldValue&gt;](SetCustomFieldValue.md)
`priority` | string
`status` | string
`suite_id` | string
`tag_ids` | Array&lt;string&gt;
`tag_names` | Array&lt;string&gt;

## Example

```typescript
import type { BulkCasesRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "action": null,
  "case_ids": null,
  "clear_suite": null,
  "custom_field_values": null,
  "priority": null,
  "status": null,
  "suite_id": null,
  "tag_ids": null,
  "tag_names": null,
} satisfies BulkCasesRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as BulkCasesRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


